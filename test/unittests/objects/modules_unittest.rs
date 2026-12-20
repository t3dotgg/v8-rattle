// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/modules-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_callbacks::module_import_phase;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_external::{External, kExternalPointerTypeTagDefault};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Data, Local_External, Local_FixedArray, Local_Function, Local_FunctionTemplate,
    Local_Int32, Local_Module, Local_ModuleRequest, Local_Number, Local_Object, Local_Promise, Local_Resolver,
    Local_Signature, Local_String_, Local_Value, MaybeLocal_Context, MaybeLocal_Function, MaybeLocal_Int32,
    MaybeLocal_Module, MaybeLocal_Object, MaybeLocal_Promise, MaybeLocal_Resolver, MaybeLocal_String_,
    MaybeLocal_Value, MaybeLocal_WasmModuleObject,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_i32};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask::microtasks_policy;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_persistent_handle::{
    Global_Context, Global_Module, Global_Object, Global_Resolver, PersistentBase_Context, PersistentBase_Module,
    PersistentBase_Object, PersistentBase_Resolver,
};
use crate::include::v8_primitive::{Int32, Null, Number, String_, String__Utf8Value, True, Undefined, new_string_type};
use crate::include::v8_promise::{
    Promise, PromiseRejectMessage, Promise_Resolver, kPromiseHandlerAddedAfterReject, kPromiseRejectWithNoHandler,
};
use crate::include::v8_script::{
    Location, Module, ModuleRequest, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask,
    ScriptCompiler_Source,
};
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string,
};
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, V8_Fatal,
};
use crate::src::copies::base::logging::{CmpEQImpl_PromiseState_PromiseState, CmpEQImpl_c72d, CmpEQImpl_i32_f64};
use crate::src::copies::lib::span::{span_const_Local_String_, span_const_u8};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_12b8, CmpEQImpl_Status_Status};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0b2f_712_70b2f, __Cr_make_unique_2492_712_12492, __Cr_make_unique_a49c_712_fa49c,
    __Cr_make_unique_bdf9_712_abdf9, __Cr_make_unique_ce96_712_6ce96, __Cr_unique_ptr_4cff_d4cff,
    __Cr_unique_ptr_a744_ba744, make_unique_0384, make_unique_128c, make_unique_1a13, make_unique_2807,
    make_unique_371b, make_unique_403c, make_unique_5ec4, make_unique_724d, make_unique_7431, make_unique_91cb,
    make_unique_92b5, make_unique_9abe, make_unique_9f72, make_unique_a745, make_unique_b05f, make_unique_b71d,
    make_unique_c2a0, make_unique_c6e6, make_unique_c72a, make_unique_c827, make_unique_d5a2, make_unique_df3a,
    make_unique_edae, make_unique_eeda, make_unique_f71f, make_unique_fb3a, make_unique_fbe7, unique_ptr_007f,
    unique_ptr_03e6, unique_ptr_1316, unique_ptr_20e7, unique_ptr_2c7d, unique_ptr_3126, unique_ptr_3d37,
    unique_ptr_4143, unique_ptr_45a0, unique_ptr_46e5, unique_ptr_4ac8, unique_ptr_4c95, unique_ptr_5548,
    unique_ptr_5a44, unique_ptr_653c, unique_ptr_759c, unique_ptr_776f, unique_ptr_7fc9, unique_ptr_8cca,
    unique_ptr_8dca, unique_ptr_DynamicImportData, unique_ptr_a0bb, unique_ptr_aebb, unique_ptr_b184, unique_ptr_b753,
    unique_ptr_c9d9, unique_ptr_cc99, unique_ptr_def0, unique_ptr_e663, unique_ptr_f90a, unique_ptr_fda5,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Global_Module;
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_Local_Value_ref_2c9a, CmpEQImpl_Local_Value_ref_Local_Value_ref, CmpEQImpl_c775,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::libc__::src::src::string::to_string_usize;

pub unsafe fn ModuleOrigin(resource_name: Local_Value, isolate: *mut Isolate) -> ScriptOrigin {
    let mut origin = rt::room!(ScriptOrigin);
    ScriptOrigin::ctor(
        &raw mut origin,
        resource_name,
        0,
        0,
        false,
        -1,
        Local_Value::new(),
        false,
        false,
        true,
        Local_Data::new(),
    );
    origin
}

pub static dep1_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_dep1_global() { rt::at_exit(dep1_global.p()); }

pub static dep2_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_dep2_global() { rt::at_exit(dep2_global.p()); }

pub unsafe fn ResolveCallback(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    let _cmp = CmpEQImpl_i32_i32(0, FixedArray::Length(Local_FixedArray::op_arrow(&raw const import_attributes)));
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    let isolate = Isolate::GetCurrent();
    if Value::StrictEquals(
        Local_String_::op_arrow(&raw const specifier) as *const Value,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./dep1.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            dep1_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local_String_::op_arrow(&raw const specifier) as *const Value,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./dep2.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            dep2_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    } else {
        Isolate::ThrowException(
            isolate,
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"boom".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
        );
        MaybeLocal_Module::new()
    }
}

pub unsafe fn ResolveCallback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Module {
    ResolveCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationFailures1_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationFailures1_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures1_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures1_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures1_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures1_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures1_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleInstantiationFailures1_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleInstantiationFailures1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleInstantiationFailures1_Test_vtable {
        destroy: ModuleTest_ModuleInstantiationFailures1_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleInstantiationFailures1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleInstantiationFailures1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleInstantiationFailures1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationFailures1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let mut module = Local_Module::new();
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import './foo.js';\nexport {} from './bar.js';".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local_Module::op_arrow(&raw const module));
            let _cmp = CmpEQImpl_i32_i32(2, FixedArray::Length(Local_FixedArray::op_arrow(&raw const module_requests)));
            rt::check!(_cmp, V8_Fatal, c"2 == module_requests->Length()");
            rt::check!(
                Data::IsModuleRequest(Local_Data::op_arrow(&FixedArray::Get(
                    Local_FixedArray::op_arrow(&raw const module_requests),
                    0
                ))),
                V8_Fatal,
                c"module_requests->Get(0)->IsModuleRequest()"
            );
            let module_request_0: Local_ModuleRequest =
                FixedArray::Get(Local_FixedArray::op_arrow(&raw const module_requests), 0).As_ModuleRequest();
            rt::check!(
                Value::StrictEquals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"./foo.js".as_ptr()
                    )) as *const Value,
                    Local_Value::new_String_(ModuleRequest::GetSpecifier(Local_ModuleRequest::op_arrow(
                        &raw const module_request_0
                    )))
                ),
                V8_Fatal,
                c"NewString(\"./foo.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let mut offset = ModuleRequest::GetSourceOffset(Local_ModuleRequest::op_arrow(&raw const module_request_0));
            let _cmp = CmpEQImpl_i32_i32(7, offset);
            rt::check!(_cmp, V8_Fatal, c"7 == offset");
            let mut loc = Module::SourceOffsetToLocation(Local_Module::op_arrow(&raw const module), offset);
            let _cmp = CmpEQImpl_i32_i32(0, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"0 == loc.GetLineNumber()");
            let _cmp = CmpEQImpl_i32_i32(7, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"7 == loc.GetColumnNumber()");
            let _cmp = CmpEQImpl_i32_i32(
                0,
                FixedArray::Length(Local_FixedArray::op_arrow(&ModuleRequest::GetImportAttributes(
                    Local_ModuleRequest::op_arrow(&raw const module_request_0),
                ))),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == module_request_0->GetImportAttributes()->Length()");
            rt::check!(
                Data::IsModuleRequest(Local_Data::op_arrow(&FixedArray::Get(
                    Local_FixedArray::op_arrow(&raw const module_requests),
                    1
                ))),
                V8_Fatal,
                c"module_requests->Get(1)->IsModuleRequest()"
            );
            let module_request_1: Local_ModuleRequest =
                FixedArray::Get(Local_FixedArray::op_arrow(&raw const module_requests), 1).As_ModuleRequest();
            rt::check!(
                Value::StrictEquals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"./bar.js".as_ptr()
                    )) as *const Value,
                    Local_Value::new_String_(ModuleRequest::GetSpecifier(Local_ModuleRequest::op_arrow(
                        &raw const module_request_1
                    )))
                ),
                V8_Fatal,
                c"NewString(\"./bar.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
            offset = ModuleRequest::GetSourceOffset(Local_ModuleRequest::op_arrow(&raw const module_request_1));
            let _cmp = CmpEQImpl_i32_i32(34, offset);
            rt::check!(_cmp, V8_Fatal, c"34 == offset");
            loc = Module::SourceOffsetToLocation(Local_Module::op_arrow(&raw const module), offset);
            let _cmp = CmpEQImpl_i32_i32(1, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"1 == loc.GetLineNumber()");
            let _cmp = CmpEQImpl_i32_i32(15, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"15 == loc.GetColumnNumber()");
            let _cmp = CmpEQImpl_i32_i32(
                0,
                FixedArray::Length(Local_FixedArray::op_arrow(&ModuleRequest::GetImportAttributes(
                    Local_ModuleRequest::op_arrow(&raw const module_request_1),
                ))),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == module_request_1->GetImportAttributes()->Length()");
        }
        // Instantiation should fail.
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch = rt::guard(&raw mut inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(ResolveCallback_plain),
                    None
                )
                .IsNothing(),
                V8_Fatal,
                c"module->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&TryCatch::Exception(&raw const inner_try_catch)),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        // Start over again...
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import './dep1.js';\nexport {} from './bar.js';".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
        }
        // dep1.js
        {
            let source_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, rt::EMPTY.as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"dep1.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            let dep1 = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                dep1_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const dep1,
            );
        }
        // Instantiation should fail because a sub-module fails to resolve.
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch_2 = rt::guard(&raw mut inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(ResolveCallback_plain),
                    None
                )
                .IsNothing(),
                V8_Fatal,
                c"module->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&TryCatch::Exception(&raw const inner_try_catch)),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        PersistentBase_Module::Reset(dep1_global.p() as *mut PersistentBase_Module);
    }
}

pub static ModuleTest_ModuleInstantiationFailures1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationFailures1_Test_test_info_() {
    *ModuleTest_ModuleInstantiationFailures1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5548);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleInstantiationFailures1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                65,
            ),
            unique_ptr_5548::release({
                *t_4.p() = __Cr_make_unique_2492_712_12492();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationFailures1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static fooModule_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_fooModule_global() { rt::at_exit(fooModule_global.p()); }

pub static barModule_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_barModule_global() { rt::at_exit(barModule_global.p()); }

pub unsafe fn ResolveCallbackWithImportAttributes(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    let isolate = Isolate::GetCurrent();
    if Value::StrictEquals(
        Local_String_::op_arrow(&raw const specifier) as *const Value,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./foo.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        let _cmp = CmpEQImpl_i32_i32(0, FixedArray::Length(Local_FixedArray::op_arrow(&raw const import_attributes)));
        rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            fooModule_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local_String_::op_arrow(&raw const specifier) as *const Value,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./bar.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        let _cmp = CmpEQImpl_i32_i32(3, FixedArray::Length(Local_FixedArray::op_arrow(&raw const import_attributes)));
        rt::check!(_cmp, V8_Fatal, c"3 == import_attributes->Length()");
        let attribute_key: Local_String_ =
            FixedArray::Get(Local_FixedArray::op_arrow(&raw const import_attributes), 0).As_Value().As_String_();
        rt::check!(
            Value::StrictEquals(
                Local_String_::op_arrow(&MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    c"a".as_ptr(),
                    new_string_type::kNormal,
                    -1
                ))) as *const Value,
                Local_Value::new_String_(attribute_key)
            ),
            V8_Fatal,
            c"String::NewFromUtf8(isolate, \"a\") .ToLocalChecked() ->StrictEquals(attribute_key)"
        );
        let attribute_value: Local_String_ =
            FixedArray::Get(Local_FixedArray::op_arrow(&raw const import_attributes), 1).As_Value().As_String_();
        rt::check!(
            Value::StrictEquals(
                Local_String_::op_arrow(&MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    c"b".as_ptr(),
                    new_string_type::kNormal,
                    -1
                ))) as *const Value,
                Local_Value::new_String_(attribute_value)
            ),
            V8_Fatal,
            c"String::NewFromUtf8(isolate, \"b\") .ToLocalChecked() ->StrictEquals(attribute_value)"
        );
        let attribute_source_offset_object =
            FixedArray::Get(Local_FixedArray::op_arrow(&raw const import_attributes), 2);
        let attribute_source_offset_int32 = MaybeLocal_Int32::ToLocalChecked(&mut Value::ToInt32(
            Local_Value::op_arrow(&attribute_source_offset_object.As_Value()),
            context,
        ));
        let attribute_source_offset = Int32::Value(Local_Int32::op_arrow(&raw const attribute_source_offset_int32));
        let _cmp = CmpEQImpl_i32_i32(61, attribute_source_offset);
        rt::check!(_cmp, V8_Fatal, c"61 == attribute_source_offset");
        let mut loc =
            Module::SourceOffsetToLocation(Local_Module::op_arrow(&raw const referrer), attribute_source_offset);
        let _cmp = CmpEQImpl_i32_i32(1, Location::GetLineNumber(&raw mut loc));
        rt::check!(_cmp, V8_Fatal, c"1 == loc.GetLineNumber()");
        let _cmp = CmpEQImpl_i32_i32(33, Location::GetColumnNumber(&raw mut loc));
        rt::check!(_cmp, V8_Fatal, c"33 == loc.GetColumnNumber()");
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            barModule_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    } else {
        Isolate::ThrowException(
            isolate,
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"boom".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
        );
        MaybeLocal_Module::new()
    }
}

pub unsafe fn ResolveCallbackWithImportAttributes_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal_Module {
    ResolveCallbackWithImportAttributes(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationWithImportAttributes_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationWithImportAttributes_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleInstantiationWithImportAttributes_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleInstantiationWithImportAttributes_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleInstantiationWithImportAttributes_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleInstantiationWithImportAttributes_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleInstantiationWithImportAttributes_Test),
    pub Setup: unsafe fn(
        *mut ModuleTest_ModuleInstantiationWithImportAttributes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleInstantiationWithImportAttributes_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleInstantiationWithImportAttributes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleInstantiationWithImportAttributes_Test_vtable {
        destroy: ModuleTest_ModuleInstantiationWithImportAttributes_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleInstantiationWithImportAttributes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleInstantiationWithImportAttributes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleInstantiationWithImportAttributes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationWithImportAttributes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let prev_import_attributes: bool = (*v8_flags.p()).harmony_import_attributes.to_bool();
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).harmony_import_attributes, true);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let mut module = Local_Module::new();
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import './foo.js' with { };\nexport {} from './bar.js' with { a: 'b' };".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local_Module::op_arrow(&raw const module));
            let _cmp = CmpEQImpl_i32_i32(2, FixedArray::Length(Local_FixedArray::op_arrow(&raw const module_requests)));
            rt::check!(_cmp, V8_Fatal, c"2 == module_requests->Length()");
            let module_request_0: Local_ModuleRequest =
                FixedArray::Get(Local_FixedArray::op_arrow(&raw const module_requests), 0).As_ModuleRequest();
            rt::check!(
                Value::StrictEquals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"./foo.js".as_ptr()
                    )) as *const Value,
                    Local_Value::new_String_(ModuleRequest::GetSpecifier(Local_ModuleRequest::op_arrow(
                        &raw const module_request_0
                    )))
                ),
                V8_Fatal,
                c"NewString(\"./foo.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let mut offset = ModuleRequest::GetSourceOffset(Local_ModuleRequest::op_arrow(&raw const module_request_0));
            let _cmp = CmpEQImpl_i32_i32(7, offset);
            rt::check!(_cmp, V8_Fatal, c"7 == offset");
            let mut loc = Module::SourceOffsetToLocation(Local_Module::op_arrow(&raw const module), offset);
            let _cmp = CmpEQImpl_i32_i32(0, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"0 == loc.GetLineNumber()");
            let _cmp = CmpEQImpl_i32_i32(7, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"7 == loc.GetColumnNumber()");
            let _cmp = CmpEQImpl_i32_i32(
                0,
                FixedArray::Length(Local_FixedArray::op_arrow(&ModuleRequest::GetImportAttributes(
                    Local_ModuleRequest::op_arrow(&raw const module_request_0),
                ))),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == module_request_0->GetImportAttributes()->Length()");
            let module_request_1: Local_ModuleRequest =
                FixedArray::Get(Local_FixedArray::op_arrow(&raw const module_requests), 1).As_ModuleRequest();
            rt::check!(
                Value::StrictEquals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"./bar.js".as_ptr()
                    )) as *const Value,
                    Local_Value::new_String_(ModuleRequest::GetSpecifier(Local_ModuleRequest::op_arrow(
                        &raw const module_request_1
                    )))
                ),
                V8_Fatal,
                c"NewString(\"./bar.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
            offset = ModuleRequest::GetSourceOffset(Local_ModuleRequest::op_arrow(&raw const module_request_1));
            let _cmp = CmpEQImpl_i32_i32(43, offset);
            rt::check!(_cmp, V8_Fatal, c"43 == offset");
            loc = Module::SourceOffsetToLocation(Local_Module::op_arrow(&raw const module), offset);
            let _cmp = CmpEQImpl_i32_i32(1, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"1 == loc.GetLineNumber()");
            let _cmp = CmpEQImpl_i32_i32(15, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"15 == loc.GetColumnNumber()");
            let import_attributes_1 =
                ModuleRequest::GetImportAttributes(Local_ModuleRequest::op_arrow(&raw const module_request_1));
            let _cmp =
                CmpEQImpl_i32_i32(3, FixedArray::Length(Local_FixedArray::op_arrow(&raw const import_attributes_1)));
            rt::check!(_cmp, V8_Fatal, c"3 == import_attributes_1->Length()");
            let attribute_key: Local_String_ =
                FixedArray::Get(Local_FixedArray::op_arrow(&raw const import_attributes_1), 0).As_String_();
            rt::check!(
                Value::StrictEquals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"a".as_ptr()
                    )) as *const Value,
                    Local_Value::new_String_(attribute_key)
                ),
                V8_Fatal,
                c"NewString(\"a\")->StrictEquals(attribute_key)"
            );
            let attribute_value: Local_String_ =
                FixedArray::Get(Local_FixedArray::op_arrow(&raw const import_attributes_1), 1).As_String_();
            rt::check!(
                Value::StrictEquals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"b".as_ptr()
                    )) as *const Value,
                    Local_Value::new_String_(attribute_value)
                ),
                V8_Fatal,
                c"NewString(\"b\")->StrictEquals(attribute_value)"
            );
            let attribute_source_offset = Int32::Value(Local_Int32::op_arrow(
                &FixedArray::Get(Local_FixedArray::op_arrow(&raw const import_attributes_1), 2).As_Int32(),
            ));
            let _cmp = CmpEQImpl_i32_i32(61, attribute_source_offset);
            rt::check!(_cmp, V8_Fatal, c"61 == attribute_source_offset");
            loc = Module::SourceOffsetToLocation(Local_Module::op_arrow(&raw const module), attribute_source_offset);
            let _cmp = CmpEQImpl_i32_i32(1, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"1 == loc.GetLineNumber()");
            let _cmp = CmpEQImpl_i32_i32(33, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"33 == loc.GetColumnNumber()");
        }
        // foo.js
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"Object.expando = 40".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"foo.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            let fooModule = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                fooModule_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const fooModule,
            );
        }
        // bar.js
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"Object.expando += 2".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"bar.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            let barModule = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                barModule_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const barModule,
            );
        }
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveCallbackWithImportAttributes_plain),
                None
            )),
            V8_Fatal,
            c"module->InstantiateModule(context(), ResolveCallbackWithImportAttributes) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        let mut result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp =
            CmpEQImpl_Status_Status(Module::kEvaluated, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise = Local_Promise::Cast_Value(MaybeLocal_Value::ToLocalChecked(&raw mut result));
        let _cmp = CmpEQImpl_PromiseState_PromiseState(
            Promise::State(Local_Promise::op_arrow(&raw const promise)),
            Promise::kFulfilled,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(&Promise::Result_(Local_Promise::op_arrow(&raw const promise)))),
            V8_Fatal,
            c"promise->Result()->IsUndefined()"
        );
        // TODO(v8:12781): One IsInt32 matcher be added in
        // gmock-support.h, we could use IsInt32 to replace
        // this.
        let res = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Object.expando".as_ptr());
        rt::check!(Value::IsInt32(Local_Value::op_arrow(&raw const res)), V8_Fatal, c"res->IsInt32()");
        let _cmp = CmpEQImpl_i32_i32(
            42,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const res),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"42 == res->Int32Value(context()).FromJust()");
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).harmony_import_attributes, prev_import_attributes);
        PersistentBase_Module::Reset(fooModule_global.p() as *mut PersistentBase_Module);
        PersistentBase_Module::Reset(barModule_global.p() as *mut PersistentBase_Module);
    }
}

pub static ModuleTest_ModuleInstantiationWithImportAttributes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationWithImportAttributes_Test_test_info_() {
    *ModuleTest_ModuleInstantiationWithImportAttributes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c7d);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleInstantiationWithImportAttributes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_2c7d::release({
                *t_4.p() = make_unique_c6e6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationWithImportAttributes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationFailures2_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationFailures2_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures2_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures2_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures2_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures2_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures2_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleInstantiationFailures2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleInstantiationFailures2_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleInstantiationFailures2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleInstantiationFailures2_Test_vtable {
        destroy: ModuleTest_ModuleInstantiationFailures2_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleInstantiationFailures2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleInstantiationFailures2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleInstantiationFailures2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationFailures2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        // root1.js
        let mut root = Local_Module::new();
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import './dep1.js'; import './dep2.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"root1.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            root = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
        }
        // dep1.js
        let mut dep1 = Local_Module::new();
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"export let x = 42".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"dep1.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            dep1 = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                dep1_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const dep1,
            );
        }
        // dep2.js
        let mut dep2 = Local_Module::new();
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import {foo} from './dep3.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"dep2.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            dep2 = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                dep2_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const dep2,
            );
        }
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch = rt::guard(&raw mut inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const root),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(ResolveCallback_plain),
                    None
                )
                .IsNothing(),
                V8_Fatal,
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&TryCatch::Exception(&raw const inner_try_catch)),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const root)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == root->GetStatus()");
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const dep1)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dep1->GetStatus()");
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const dep2)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dep2->GetStatus()");
        }
        // Change dep2.js
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import {foo} from './dep2.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"dep2.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_4 = rt::guard(&raw mut source);
            dep2 = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                dep2_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const dep2,
            );
        }
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch_2 = rt::guard(&raw mut inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const root),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(ResolveCallback_plain),
                    None
                )
                .IsNothing(),
                V8_Fatal,
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                !Value::StrictEquals(
                    Local_Value::op_arrow(&TryCatch::Exception(&raw const inner_try_catch)),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"!inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const root)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == root->GetStatus()");
            let _cmp = CmpEQImpl_Status_Status(
                Module::kInstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const dep1)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == dep1->GetStatus()");
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const dep2)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dep2->GetStatus()");
        }
        // Change dep2.js again
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import {foo} from './dep3.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"dep2.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_5 = rt::guard(&raw mut source);
            dep2 = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                dep2_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const dep2,
            );
        }
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch_3 = rt::guard(&raw mut inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const root),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(ResolveCallback_plain),
                    None
                )
                .IsNothing(),
                V8_Fatal,
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&TryCatch::Exception(&raw const inner_try_catch)),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const root)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == root->GetStatus()");
            let _cmp = CmpEQImpl_Status_Status(
                Module::kInstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const dep1)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == dep1->GetStatus()");
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const dep2)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dep2->GetStatus()");
        }
        PersistentBase_Module::Reset(dep1_global.p() as *mut PersistentBase_Module);
        PersistentBase_Module::Reset(dep2_global.p() as *mut PersistentBase_Module);
    }
}

pub static ModuleTest_ModuleInstantiationFailures2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationFailures2_Test_test_info_() {
    *ModuleTest_ModuleInstantiationFailures2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46e5);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleInstantiationFailures2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                290,
            ),
            unique_ptr_46e5::release({
                *t_4.p() = make_unique_d5a2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationFailures2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub unsafe fn CompileSpecifierAsModuleResolveCallback(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    let _cmp = CmpEQImpl_i32_i32(0, FixedArray::Length(Local_FixedArray::op_arrow(&raw const import_attributes)));
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    let isolate = Isolate::GetCurrent();
    let origin = ModuleOrigin(
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"module.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
        isolate,
    );
    let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        specifier,
        &raw const origin,
        std::ptr::null_mut::<ScriptCompiler_CachedData>(),
        std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
    );
    let _source = rt::guard(&raw mut source);
    MaybeLocal_Module::new_Module(MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
        isolate,
        &raw mut source,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
    )))
}

pub unsafe fn CompileSpecifierAsModuleResolveCallback_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal_Module {
    CompileSpecifierAsModuleResolveCallback(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluation_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluation_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleEvaluation_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleEvaluation_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleEvaluation_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleEvaluation_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleEvaluation_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleEvaluation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleEvaluation_Test_VTABLE: rt::Const<(rt::VTable<ModuleTest_ModuleEvaluation_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleTest_ModuleEvaluation_Test_vtable {
            destroy: ModuleTest_ModuleEvaluation_Test::dtor,
            delete: |p0| unsafe {
                ModuleTest_ModuleEvaluation_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ModuleTest_ModuleEvaluation_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ModuleTest_ModuleEvaluation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let source_text = v8_TestWithIsolate::NewString(
            this as *mut v8_TestWithIsolate,
            c"import 'Object.expando = 5';import 'Object.expando *= 2';".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"file.js".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        let mut result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp =
            CmpEQImpl_Status_Status(Module::kEvaluated, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise: Local_Promise = MaybeLocal_Value::ToLocalChecked(&raw mut result).As_Promise();
        let _cmp = CmpEQImpl_PromiseState_PromiseState(
            Promise::State(Local_Promise::op_arrow(&raw const promise)),
            Promise::kFulfilled,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(&Promise::Result_(Local_Promise::op_arrow(&raw const promise)))),
            V8_Fatal,
            c"promise->Result()->IsUndefined()"
        );
        // TODO(v8:12781): One IsInt32 matcher be added in
        // gmock-support.h, we could use IsInt32 to replace
        // this.
        let res = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Object.expando".as_ptr());
        rt::check!(Value::IsInt32(Local_Value::op_arrow(&raw const res)), V8_Fatal, c"res->IsInt32()");
        let _cmp = CmpEQImpl_i32_i32(
            10,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const res),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"10 == res->Int32Value(context()).FromJust()");
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleEvaluation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluation_Test_test_info_() {
    *ModuleTest_ModuleEvaluation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3126);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleEvaluation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    387,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                387,
            ),
            unique_ptr_3126::release({
                *t_4.p() = make_unique_c827();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationError1_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationError1_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleEvaluationError1_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleEvaluationError1_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleEvaluationError1_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleEvaluationError1_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleEvaluationError1_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleEvaluationError1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleEvaluationError1_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleEvaluationError1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleEvaluationError1_Test_vtable {
        destroy: ModuleTest_ModuleEvaluationError1_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleEvaluationError1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleEvaluationError1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleEvaluationError1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationError1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let source_text = v8_TestWithIsolate::NewString(
            this as *mut v8_TestWithIsolate,
            c"Object.x = (Object.x || 0) + 1; throw 'boom';".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"file.js".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch = rt::guard(&raw mut inner_try_catch);
            let mut result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let _cmp =
                CmpEQImpl_Status_Status(Module::kErrored, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
            let exception = Module::GetException(Local_Module::op_arrow(&raw const module));
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&raw const exception),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(v8:12781): One IsInt32 matcher be added in
            // gmock-support.h, we could use IsInt32 to replace
            // this.
            let res = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Object.x".as_ptr());
            rt::check!(Value::IsInt32(Local_Value::op_arrow(&raw const res)), V8_Fatal, c"res->IsInt32()");
            let _cmp = CmpEQImpl_i32_i32(
                1,
                Maybe_i32::FromJust(&mut Value::Int32Value(
                    Local_Value::op_arrow(&raw const res),
                    TestWithContext::context(this as *const TestWithContext),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"1 == res->Int32Value(context()).FromJust()");
            rt::check!(!TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"!inner_try_catch.HasCaught()");
            let promise: Local_Promise = MaybeLocal_Value::ToLocalChecked(&raw mut result).As_Promise();
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &Promise::Result_(Local_Promise::op_arrow(&raw const promise)),
                &Module::GetException(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"promise->Result() == module->GetException()");
        }
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch_2 = rt::guard(&raw mut inner_try_catch);
            let mut result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let _cmp =
                CmpEQImpl_Status_Status(Module::kErrored, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
            let exception = Module::GetException(Local_Module::op_arrow(&raw const module));
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&raw const exception),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(v8:12781): One IsInt32 matcher be added in
            // gmock-support.h, we could use IsInt32 to replace
            // this.
            let res = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Object.x".as_ptr());
            rt::check!(Value::IsInt32(Local_Value::op_arrow(&raw const res)), V8_Fatal, c"res->IsInt32()");
            let _cmp = CmpEQImpl_i32_i32(
                1,
                Maybe_i32::FromJust(&mut Value::Int32Value(
                    Local_Value::op_arrow(&raw const res),
                    TestWithContext::context(this as *const TestWithContext),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"1 == res->Int32Value(context()).FromJust()");
            rt::check!(!TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"!inner_try_catch.HasCaught()");
            let promise: Local_Promise = MaybeLocal_Value::ToLocalChecked(&raw mut result).As_Promise();
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &Promise::Result_(Local_Promise::op_arrow(&raw const promise)),
                &Module::GetException(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"promise->Result() == module->GetException()");
        }
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleEvaluationError1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationError1_Test_test_info_() {
    *ModuleTest_ModuleEvaluationError1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_007f);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleEvaluationError1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    423,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                423,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                423,
            ),
            unique_ptr_007f::release({
                *t_4.p() = make_unique_c72a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationError1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static failure_module_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_failure_module_global() { rt::at_exit(failure_module_global.p()); }

pub static dependent_module_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_dependent_module_global() { rt::at_exit(dependent_module_global.p()); }

pub unsafe fn ResolveCallbackForModuleEvaluationError2(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    let _cmp = CmpEQImpl_i32_i32(0, FixedArray::Length(Local_FixedArray::op_arrow(&raw const import_attributes)));
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    let isolate = Isolate::GetCurrent();
    if Value::StrictEquals(
        Local_String_::op_arrow(&raw const specifier) as *const Value,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./failure.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            failure_module_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    } else {
        rt::check!(
            Value::StrictEquals(
                Local_String_::op_arrow(&raw const specifier) as *const Value,
                Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    c"./dependent.js".as_ptr(),
                    new_string_type::kNormal,
                    -1
                )))
            ),
            V8_Fatal,
            c"specifier->StrictEquals( String::NewFromUtf8(isolate, \"./dependent.js\").ToLocalChecked())"
        );
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            dependent_module_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    }
}

pub unsafe fn ResolveCallbackForModuleEvaluationError2_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal_Module {
    ResolveCallbackForModuleEvaluationError2(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationError2_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationError2_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleEvaluationError2_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleEvaluationError2_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleEvaluationError2_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleEvaluationError2_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleEvaluationError2_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleEvaluationError2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleEvaluationError2_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleEvaluationError2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleEvaluationError2_Test_vtable {
        destroy: ModuleTest_ModuleEvaluationError2_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleEvaluationError2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleEvaluationError2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleEvaluationError2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationError2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let failure_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"throw 'boom';".as_ptr());
        let failure_origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"failure.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut failure_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            failure_text,
            &raw const failure_origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _failure_source = rt::guard(&raw mut failure_source);
        let failure_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut failure_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        PersistentBase_Module::Reset_Module(
            failure_module_global.p() as *mut PersistentBase_Module,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw const failure_module,
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const failure_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == failure_module->GetStatus()");
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const failure_module),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveCallbackForModuleEvaluationError2_plain),
                None
            )),
            V8_Fatal,
            c"failure_module ->InstantiateModule(context(), ResolveCallbackForModuleEvaluationError2) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const failure_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == failure_module->GetStatus()");
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch = rt::guard(&raw mut inner_try_catch);
            let mut result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(Module::Evaluate(
                Local_Module::op_arrow(&raw const failure_module),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kErrored,
                Module::GetStatus(Local_Module::op_arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == failure_module->GetStatus()");
            let exception = Module::GetException(Local_Module::op_arrow(&raw const failure_module));
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&raw const exception),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            rt::check!(!TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"!inner_try_catch.HasCaught()");
            let promise: Local_Promise = MaybeLocal_Value::ToLocalChecked(&raw mut result).As_Promise();
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &Promise::Result_(Local_Promise::op_arrow(&raw const promise)),
                &Module::GetException(Local_Module::op_arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"promise->Result() == failure_module->GetException()");
        }
        let dependent_text = v8_TestWithIsolate::NewString(
            this as *mut v8_TestWithIsolate,
            c"import './failure.js'; export const c = 123;".as_ptr(),
        );
        let dependent_origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"dependent.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut dependent_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            dependent_text,
            &raw const dependent_origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _dependent_source = rt::guard(&raw mut dependent_source);
        let dependent_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut dependent_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        PersistentBase_Module::Reset_Module(
            dependent_module_global.p() as *mut PersistentBase_Module,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw const dependent_module,
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const dependent_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dependent_module->GetStatus()");
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const dependent_module),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveCallbackForModuleEvaluationError2_plain),
                None
            )),
            V8_Fatal,
            c"dependent_module ->InstantiateModule(context(), ResolveCallbackForModuleEvaluationError2) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const dependent_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == dependent_module->GetStatus()");
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch_2 = rt::guard(&raw mut inner_try_catch);
            let mut result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(Module::Evaluate(
                Local_Module::op_arrow(&raw const dependent_module),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kErrored,
                Module::GetStatus(Local_Module::op_arrow(&raw const dependent_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == dependent_module->GetStatus()");
            let exception = Module::GetException(Local_Module::op_arrow(&raw const dependent_module));
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&raw const exception),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &raw const exception,
                &Module::GetException(Local_Module::op_arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"exception == failure_module->GetException()");
            rt::check!(!TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"!inner_try_catch.HasCaught()");
            let promise: Local_Promise = MaybeLocal_Value::ToLocalChecked(&raw mut result).As_Promise();
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &Promise::Result_(Local_Promise::op_arrow(&raw const promise)),
                &Module::GetException(Local_Module::op_arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"promise->Result() == failure_module->GetException()");
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&Module::GetException(Local_Module::op_arrow(&raw const failure_module))),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"failure_module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
        }
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        PersistentBase_Module::Reset(failure_module_global.p() as *mut PersistentBase_Module);
        PersistentBase_Module::Reset(dependent_module_global.p() as *mut PersistentBase_Module);
    }
}

pub static ModuleTest_ModuleEvaluationError2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationError2_Test_test_info_() {
    *ModuleTest_ModuleEvaluationError2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a0bb);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleEvaluationError2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    507,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                507,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                507,
            ),
            unique_ptr_a0bb::release({
                *t_4.p() = make_unique_128c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationError2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationCompletion1_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationCompletion1_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion1_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion1_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion1_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion1_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion1_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleEvaluationCompletion1_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleEvaluationCompletion1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleEvaluationCompletion1_Test_vtable {
        destroy: ModuleTest_ModuleEvaluationCompletion1_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleEvaluationCompletion1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleEvaluationCompletion1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleEvaluationCompletion1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationCompletion1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let sources: [*const i8; 17] = [
            rt::EMPTY.as_ptr(),
            c"var a = 1".as_ptr(),
            c"import '42'".as_ptr(),
            c"export * from '42'".as_ptr(),
            c"export {} from '42'".as_ptr(),
            c"export {}".as_ptr(),
            c"var a = 1; export {a}".as_ptr(),
            c"export function foo() {}".as_ptr(),
            c"export class C extends null {}".as_ptr(),
            c"export let a = 1".as_ptr(),
            c"export default 1".as_ptr(),
            c"export default function foo() {}".as_ptr(),
            c"export default function () {}".as_ptr(),
            c"export default (function () {})".as_ptr(),
            c"export default class C extends null {}".as_ptr(),
            c"export default (class C extends null {})".as_ptr(),
            c"for (var i = 0; i < 5; ++i) {}".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            let source_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, src);
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kInstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            // Evaluate twice.
            let result_1 = Local_Value::new_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kEvaluated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let result_2 = Local_Value::new_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kEvaluated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let promise: Local_Promise = result_1.As_Promise();
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local_Value::op_arrow(&Promise::Result_(Local_Promise::op_arrow(
                    &raw const promise
                )))),
                V8_Fatal,
                c"promise->Result()->IsUndefined()"
            );
            // Second evaluation should return the same promise.
            let promise_too: Local_Promise = result_2.As_Promise();
            let _cmp = CmpEQImpl_c775(&raw const promise, &raw const promise_too);
            rt::check!(_cmp, V8_Fatal, c"promise == promise_too");
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise_too)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise_too->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local_Value::op_arrow(&Promise::Result_(Local_Promise::op_arrow(
                    &raw const promise_too
                )))),
                V8_Fatal,
                c"promise_too->Result()->IsUndefined()"
            );
        }
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleEvaluationCompletion1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationCompletion1_Test_test_info_() {
    *ModuleTest_ModuleEvaluationCompletion1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a44);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleEvaluationCompletion1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    580,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                580,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                580,
            ),
            unique_ptr_5a44::release({
                *t_4.p() = make_unique_5ec4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationCompletion1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationCompletion2_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationCompletion2_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion2_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion2_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion2_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion2_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion2_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleEvaluationCompletion2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleEvaluationCompletion2_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleEvaluationCompletion2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleEvaluationCompletion2_Test_vtable {
        destroy: ModuleTest_ModuleEvaluationCompletion2_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleEvaluationCompletion2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleEvaluationCompletion2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleEvaluationCompletion2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationCompletion2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let sources: [*const i8; 16] = [
            c"'gaga'; ".as_ptr(),
            c"'gaga'; var a = 1".as_ptr(),
            c"'gaga'; import '42'".as_ptr(),
            c"'gaga'; export * from '42'".as_ptr(),
            c"'gaga'; export {} from '42'".as_ptr(),
            c"'gaga'; export {}".as_ptr(),
            c"'gaga'; var a = 1; export {a}".as_ptr(),
            c"'gaga'; export function foo() {}".as_ptr(),
            c"'gaga'; export class C extends null {}".as_ptr(),
            c"'gaga'; export let a = 1".as_ptr(),
            c"'gaga'; export default 1".as_ptr(),
            c"'gaga'; export default function foo() {}".as_ptr(),
            c"'gaga'; export default function () {}".as_ptr(),
            c"'gaga'; export default (function () {})".as_ptr(),
            c"'gaga'; export default class C extends null {}".as_ptr(),
            c"'gaga'; export default (class C extends null {})".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            let source_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, src);
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kInstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let result_1 = Local_Value::new_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kEvaluated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let result_2 = Local_Value::new_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kEvaluated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let promise: Local_Promise = result_1.As_Promise();
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local_Value::op_arrow(&Promise::Result_(Local_Promise::op_arrow(
                    &raw const promise
                )))),
                V8_Fatal,
                c"promise->Result()->IsUndefined()"
            );
            // Second Evaluation should return the same promise.
            let promise_too: Local_Promise = result_2.As_Promise();
            let _cmp = CmpEQImpl_c775(&raw const promise, &raw const promise_too);
            rt::check!(_cmp, V8_Fatal, c"promise == promise_too");
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise_too)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise_too->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local_Value::op_arrow(&Promise::Result_(Local_Promise::op_arrow(
                    &raw const promise_too
                )))),
                V8_Fatal,
                c"promise_too->Result()->IsUndefined()"
            );
        }
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleEvaluationCompletion2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationCompletion2_Test_test_info_() {
    *ModuleTest_ModuleEvaluationCompletion2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4143);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleEvaluationCompletion2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    636,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                636,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                636,
            ),
            unique_ptr_4143::release({
                *t_4.p() = make_unique_724d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationCompletion2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleNamespace_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleNamespace_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleNamespace_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleNamespace_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleNamespace_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleNamespace_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleNamespace_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleNamespace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleNamespace_Test_VTABLE: rt::Const<(rt::VTable<ModuleTest_ModuleNamespace_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleTest_ModuleNamespace_Test_vtable {
            destroy: ModuleTest_ModuleNamespace_Test::dtor,
            delete: |p0| unsafe {
                ModuleTest_ModuleNamespace_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ModuleTest_ModuleNamespace_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ModuleTest_ModuleNamespace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleNamespace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let ReferenceError = MaybeLocal_Object::ToLocalChecked(&mut Value::ToObject(
            Local_Value::op_arrow(&v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"ReferenceError".as_ptr(),
            )),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let source_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"import {a, b} from 'export var a = 1; export let b = 2';export function geta() {return a};export function getb() {return b};export let radio = 3;export var gaga = 4;".as_ptr());
        let origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"file.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        let ns =
            Module::GetModuleNamespace(Local_Module::op_arrow(&raw const module), module_import_phase::kEvaluation);
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        let nsobj = MaybeLocal_Object::ToLocalChecked(&mut Value::ToObject(
            Local_Value::op_arrow(&raw const ns),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = CmpEQImpl_12b8(
            &MaybeLocal_Context::ToLocalChecked(&mut Object::GetCreationContext_Isolate_ptr(
                Local_Object::op_arrow(&raw const nsobj),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            )),
            &TestWithContext::context(this as *const TestWithContext),
        );
        rt::check!(_cmp, V8_Fatal, c"nsobj->GetCreationContext(isolate()).ToLocalChecked() == context()");
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
                &mut Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const nsobj),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"a".as_ptr()
                    ))
                )
            ))),
            V8_Fatal,
            c"nsobj->Get(context(), NewString(\"a\")).ToLocalChecked()->IsUndefined()"
        );
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
                &mut Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const nsobj),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"b".as_ptr()
                    ))
                )
            ))),
            V8_Fatal,
            c"nsobj->Get(context(), NewString(\"b\")).ToLocalChecked()->IsUndefined()"
        );
        // geta
        let geta = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"geta".as_ptr())),
        ));
        let a = MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow(&geta.As_Function()),
            TestWithContext::context(this as *const TestWithContext),
            geta,
            0,
            std::ptr::null_mut::<Local_Value>(),
        ));
        rt::check!(Value::IsUndefined(Local_Value::op_arrow(&raw const a)), V8_Fatal, c"a->IsUndefined()");
        // getb
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch = rt::guard(&raw mut inner_try_catch);
            let getb = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const nsobj),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"getb".as_ptr(),
                )),
            ));
            rt::check!(
                Function::Call(
                    Local_Function::op_arrow(&getb.As_Function()),
                    TestWithContext::context(this as *const TestWithContext),
                    getb,
                    0,
                    std::ptr::null_mut::<Local_Value>()
                )
                .IsEmpty(),
                V8_Fatal,
                c"getb.As<v8::Function>()->Call(context(), getb, 0, nullptr).IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Maybe_bool::FromJust(&mut Value::InstanceOf(
                    Local_Value::op_arrow(&TryCatch::Exception(&raw const inner_try_catch)),
                    TestWithContext::context(this as *const TestWithContext),
                    ReferenceError
                )),
                V8_Fatal,
                c"inner_try_catch.Exception() ->InstanceOf(context(), ReferenceError) .FromJust()"
            );
        }
        // radio
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch_2 = rt::guard(&raw mut inner_try_catch);
            rt::check!(
                Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const nsobj),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"radio".as_ptr()
                    ))
                )
                .IsEmpty(),
                V8_Fatal,
                c"nsobj->Get(context(), NewString(\"radio\")).IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Maybe_bool::FromJust(&mut Value::InstanceOf(
                    Local_Value::op_arrow(&TryCatch::Exception(&raw const inner_try_catch)),
                    TestWithContext::context(this as *const TestWithContext),
                    ReferenceError
                )),
                V8_Fatal,
                c"inner_try_catch.Exception() ->InstanceOf(context(), ReferenceError) .FromJust()"
            );
        }
        // gaga
        let gaga = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"gaga".as_ptr())),
        ));
        rt::check!(Value::IsUndefined(Local_Value::op_arrow(&raw const gaga)), V8_Fatal, c"gaga->IsUndefined()");
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp =
            CmpEQImpl_Status_Status(Module::kEvaluated, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        // geta
        let geta = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"geta".as_ptr())),
        ));
        let a = MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow(&geta.As_Function()),
            TestWithContext::context(this as *const TestWithContext),
            geta,
            0,
            std::ptr::null_mut::<Local_Value>(),
        ));
        let _cmp = CmpEQImpl_i32_i32(
            1,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const a),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == a->Int32Value(context()).FromJust()");
        // getb
        let getb = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"getb".as_ptr())),
        ));
        let b = MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow(&getb.As_Function()),
            TestWithContext::context(this as *const TestWithContext),
            getb,
            0,
            std::ptr::null_mut::<Local_Value>(),
        ));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const b),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == b->Int32Value(context()).FromJust()");
        // radio
        let radio = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"radio".as_ptr())),
        ));
        let _cmp = CmpEQImpl_i32_i32(
            3,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const radio),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == radio->Int32Value(context()).FromJust()");
        // gaga
        let gaga = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"gaga".as_ptr())),
        ));
        let _cmp = CmpEQImpl_i32_i32(
            4,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const gaga),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == gaga->Int32Value(context()).FromJust()");
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleNamespace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleNamespace_Test_test_info_() {
    *ModuleTest_ModuleNamespace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b184);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleNamespace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    690,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                690,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                690,
            ),
            unique_ptr_b184::release({
                *t_4.p() = make_unique_2807();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleNamespace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwait_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwait_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwait_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwait_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwait_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwait_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwait_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwait_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleEvaluationTopLevelAwait_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleEvaluationTopLevelAwait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleEvaluationTopLevelAwait_Test_vtable {
        destroy: ModuleTest_ModuleEvaluationTopLevelAwait_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleEvaluationTopLevelAwait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleEvaluationTopLevelAwait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleEvaluationTopLevelAwait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationTopLevelAwait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let sources: [*const i8; 3] =
            [c"await 42".as_ptr(), c"import 'await 42';".as_ptr(), c"import '42'; import 'await 42';".as_ptr()];
        for src in rt::values_in(&raw const sources) {
            let source_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, src);
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kInstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise = Local_Promise::Cast_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kEvaluated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local_Value::op_arrow(&Promise::Result_(Local_Promise::op_arrow(
                    &raw const promise
                )))),
                V8_Fatal,
                c"promise->Result()->IsUndefined()"
            );
            rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        }
    }
}

pub static ModuleTest_ModuleEvaluationTopLevelAwait_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationTopLevelAwait_Test_test_info_() {
    *ModuleTest_ModuleEvaluationTopLevelAwait_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c95);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleEvaluationTopLevelAwait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    795,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                795,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                795,
            ),
            unique_ptr_4c95::release({
                *t_4.p() = make_unique_f71f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationTopLevelAwait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwaitError_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwaitError_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitError_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitError_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitError_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitError_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitError_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleEvaluationTopLevelAwaitError_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleEvaluationTopLevelAwaitError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleEvaluationTopLevelAwaitError_Test_vtable {
        destroy: ModuleTest_ModuleEvaluationTopLevelAwaitError_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleEvaluationTopLevelAwaitError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleEvaluationTopLevelAwaitError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleEvaluationTopLevelAwaitError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationTopLevelAwaitError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let sources: [*const i8; 3] = [
            c"await 42; throw 'boom';".as_ptr(),
            c"import 'await 42; throw \"boom\";';".as_ptr(),
            c"import '42'; import 'await 42; throw \"boom\";';".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch = rt::guard(&raw mut try_catch);
            let source_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, src);
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kInstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise = Local_Promise::Cast_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp =
                CmpEQImpl_Status_Status(Module::kErrored, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&Promise::Result_(Local_Promise::op_arrow(&raw const promise))),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"promise->Result()->StrictEquals(NewString(\"boom\"))"
            );
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&Module::GetException(Local_Module::op_arrow(&raw const module))),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
            rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        }
    }
}

pub static ModuleTest_ModuleEvaluationTopLevelAwaitError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationTopLevelAwaitError_Test_test_info_() {
    *ModuleTest_ModuleEvaluationTopLevelAwaitError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_20e7);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleEvaluationTopLevelAwaitError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    825,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                825,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                825,
            ),
            unique_ptr_20e7::release({
                *t_4.p() = make_unique_92b5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationTopLevelAwaitError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicImportData {
    pub isolate: *mut Isolate,
    pub resolver: Global_Resolver,
    pub context: Global_Context,
    pub should_resolve: bool,
}

impl DynamicImportData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Context::dtor(&raw mut (*this).context);
        Global_Resolver::dtor(&raw mut (*this).resolver);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate_: *mut Isolate,
        resolver_: Local_Resolver,
        context_: Local_Context,
        should_resolve_: bool,
    ) {
        (*this).isolate = isolate_;
        (*this).resolver = Global_Resolver::new();
        (*this).context = Global_Context::new();
        (*this).should_resolve = should_resolve_;
        PersistentBase_Resolver::Reset_Resolver(&raw mut (*this).resolver.base, (*this).isolate, &raw const resolver_);
        PersistentBase_Context::Reset_Context(&raw mut (*this).context.base, (*this).isolate, &raw const context_);
    }
}

pub unsafe fn DoHostImportModuleDynamically(data: Local_Data) {
    let mut import_data_ = unique_ptr_DynamicImportData::new_aa85(External::Value(
        Local_External::op_arrow(&data.As_External()),
        kExternalPointerTypeTagDefault,
    ) as *mut DynamicImportData);
    let _import_data_ = rt::guard(&raw mut import_data_);
    let isolate = (*import_data_.op_arrow()).isolate;
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let resolver = PersistentBase_Resolver::Get(&raw const (*import_data_.op_arrow()).resolver.base, isolate);
    let realm = PersistentBase_Context::Get(&raw const (*import_data_.op_arrow()).context.base, isolate);
    let mut context_scope = rt::room!(Context_Scope);
    Context_Scope::ctor(&raw mut context_scope, realm);
    let _context_scope = rt::guard(&raw mut context_scope);
    if (*import_data_.op_arrow()).should_resolve {
        Maybe_bool::ToChecked(&Promise_Resolver::Resolve(
            Local_Resolver::op_arrow(&raw const resolver),
            realm,
            Local_Value::new_Boolean(True(isolate)),
        ));
    } else {
        Maybe_bool::ToChecked(&Promise_Resolver::Reject(
            Local_Resolver::op_arrow(&raw const resolver),
            realm,
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"boom".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
        ));
    }
}

pub unsafe fn DoHostImportModuleDynamically_plain(p0: usize) { DoHostImportModuleDynamically(rt::same_bytes(p0)) }

pub unsafe fn HostImportModuleDynamicallyCallbackResolve(
    context: Local_Context,
    host_defined_options: Local_Data,
    resource_name: Local_Value,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
) -> MaybeLocal_Promise {
    let isolate = Isolate::GetCurrent();
    let resolver = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(context));
    let data: *mut DynamicImportData = rt::operator_new(size_of::<DynamicImportData>()) as *mut DynamicImportData;
    DynamicImportData::ctor(data, isolate, resolver, context, true);
    let this_2 = Context::GetMicrotaskQueue(Local_Context::op_arrow(&raw const context));
    MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
        this_2 as *mut MicrotaskQueue,
        isolate,
        Some(DoHostImportModuleDynamically_plain),
        Local_Data::new_External(External::New(isolate, data as *mut rt::c_void, kExternalPointerTypeTagDefault)),
    );
    MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const resolver)))
}

pub unsafe fn HostImportModuleDynamicallyCallbackResolve_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> MaybeLocal_Promise {
    HostImportModuleDynamicallyCallbackResolve(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn HostImportModuleDynamicallyCallbackReject(
    context: Local_Context,
    host_defined_options: Local_Data,
    resource_name: Local_Value,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
) -> MaybeLocal_Promise {
    let isolate = Isolate::GetCurrent();
    let resolver = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(context));
    let data: *mut DynamicImportData = rt::operator_new(size_of::<DynamicImportData>()) as *mut DynamicImportData;
    DynamicImportData::ctor(data, isolate, resolver, context, false);
    let this_2 = Context::GetMicrotaskQueue(Local_Context::op_arrow(&raw const context));
    MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
        this_2 as *mut MicrotaskQueue,
        isolate,
        Some(DoHostImportModuleDynamically_plain),
        Local_Data::new_External(External::New(isolate, data as *mut rt::c_void, kExternalPointerTypeTagDefault)),
    );
    MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const resolver)))
}

pub unsafe fn HostImportModuleDynamicallyCallbackReject_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> MaybeLocal_Promise {
    HostImportModuleDynamicallyCallbackReject(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test),
    pub Setup: unsafe fn(
        *mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test_vtable {
        destroy: ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        Isolate::SetMicrotasksPolicy(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            microtasks_policy::kExplicit,
        );
        Isolate::SetHostImportModuleDynamicallyCallback(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(HostImportModuleDynamicallyCallbackResolve_plain),
        );
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let sources: [*const i8; 3] = [
            c"await import('foo');".as_ptr(),
            c"import 'await import(\"foo\");';".as_ptr(),
            c"import '42'; import 'await import(\"foo\");';".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            let source_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, src);
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kInstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise = Local_Promise::Cast_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kEvaluated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kPending,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kPending");
            rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
            Isolate::PerformMicrotaskCheckpoint(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
        }
    }
}

pub static ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test_test_info_() {
    *ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e663);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleEvaluationTopLevelAwaitDynamicImport".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    926,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                926,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                926,
            ),
            unique_ptr_e663::release({
                *t_4.p() = make_unique_7431();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test),
    pub Setup: unsafe fn(
        *mut ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test_vtable {
        destroy: ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        Isolate::SetMicrotasksPolicy(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            microtasks_policy::kExplicit,
        );
        Isolate::SetHostImportModuleDynamicallyCallback(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(HostImportModuleDynamicallyCallbackReject_plain),
        );
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let sources: [*const i8; 3] = [
            c"await import('foo');".as_ptr(),
            c"import 'await import(\"foo\");';".as_ptr(),
            c"import '42'; import 'await import(\"foo\");';".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            let source_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, src);
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kInstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise = Local_Promise::Cast_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kEvaluated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kPending,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kPending");
            rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
            Isolate::PerformMicrotaskCheckpoint(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _cmp =
                CmpEQImpl_Status_Status(Module::kErrored, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
            let _cmp = CmpEQImpl_PromiseState_PromiseState(
                Promise::State(Local_Promise::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&Promise::Result_(Local_Promise::op_arrow(&raw const promise))),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"promise->Result()->StrictEquals(NewString(\"boom\"))"
            );
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&Module::GetException(Local_Module::op_arrow(&raw const module))),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
            rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        }
    }
}

pub static ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test_test_info_() {
    *ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f90a);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleEvaluationTopLevelAwaitDynamicImportError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    962,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                962,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                962,
            ),
            unique_ptr_f90a::release({
                *t_4.p() = make_unique_fb3a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_TerminateExecutionTopLevelAwaitSync_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitSync_Test),
    pub delete: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitSync_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitSync_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitSync_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitSync_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitSync_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_vtable {
        destroy: ModuleTest_TerminateExecutionTopLevelAwaitSync_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_TerminateExecutionTopLevelAwaitSync_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_TerminateExecutionTopLevelAwaitSync_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_TerminateExecutionTopLevelAwaitSync_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        Maybe_bool::ToChecked(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"terminate".as_ptr(),
            )),
            Local_Value::new_Function(MaybeLocal_Function::ToLocalChecked(&mut Function::New(
                TestWithContext::context(this as *const TestWithContext),
                ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_TestBody_Lambda::to_fn(
                    &ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_TestBody_Lambda { _empty: 0 },
                ),
                Local_Data::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            ))),
        ));
        let source_text =
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"terminate(); while (true) {}".as_ptr());
        let origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"file.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        rt::check!(
            Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext)
            )
            .IsEmpty(),
            V8_Fatal,
            c"module->Evaluate(context()).IsEmpty()"
        );
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(TryCatch::HasTerminated(&raw const try_catch), V8_Fatal, c"try_catch.HasTerminated()");
        let _cmp =
            CmpEQImpl_Status_Status(Module::GetStatus(Local_Module::op_arrow(&raw const module)), Module::kErrored);
        rt::check!(_cmp, V8_Fatal, c"module->GetStatus() == Module::kErrored");
        let _cmp = CmpEQImpl_Local_Value_ref_2c9a(
            &Module::GetException(Local_Module::op_arrow(&raw const module)),
            &Null(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)),
        );
        rt::check!(_cmp, V8_Fatal, c"module->GetException() == v8::Null(isolate())");
    }
}

pub static ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_test_info_() {
    *ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8cca);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateExecutionTopLevelAwaitSync".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1002,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1002,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1002,
            ),
            unique_ptr_8cca::release({
                *t_4.p() = make_unique_9abe();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_TerminateExecutionTopLevelAwaitSync_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

impl ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo_Value) {
        Isolate::TerminateExecution(FunctionCallbackInfo_Value::GetIsolate(info));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_TestBody_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test),
    pub delete: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_vtable {
        destroy: ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        Maybe_bool::ToChecked(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"terminate".as_ptr(),
            )),
            Local_Value::new_Function(MaybeLocal_Function::ToLocalChecked(&mut Function::New(
                TestWithContext::context(this as *const TestWithContext),
                ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_TestBody_Lambda::to_fn(
                    &ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_TestBody_Lambda { _empty: 0 },
                ),
                Local_Data::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            ))),
        ));
        let eval_promise = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(TestWithContext::context(
            this as *const TestWithContext,
        )));
        Maybe_bool::ToChecked(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"evalPromise".as_ptr(),
            )),
            Local_Value::new_Resolver(eval_promise),
        ));
        let source_text = v8_TestWithIsolate::NewString(
            this as *mut v8_TestWithIsolate,
            c"await evalPromise; terminate(); while (true) {}".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"file.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let promise = Local_Promise::Cast_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        )));
        let _cmp =
            CmpEQImpl_Status_Status(Module::GetStatus(Local_Module::op_arrow(&raw const module)), Module::kEvaluated);
        rt::check!(_cmp, V8_Fatal, c"module->GetStatus() == Module::kEvaluated");
        let _cmp = CmpEQImpl_PromiseState_PromiseState(
            Promise::State(Local_Promise::op_arrow(&raw const promise)),
            Promise::kPending,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == Promise::PromiseState::kPending");
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        rt::check!(!TryCatch::HasTerminated(&raw const try_catch), V8_Fatal, c"!try_catch.HasTerminated()");
        Maybe_bool::ToChecked(&Promise_Resolver::Resolve(
            Local_Resolver::op_arrow(&raw const eval_promise),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_Primitive(Undefined(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate))),
        ));
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(TryCatch::HasTerminated(&raw const try_catch), V8_Fatal, c"try_catch.HasTerminated()");
        let _cmp = CmpEQImpl_PromiseState_PromiseState(
            Promise::State(Local_Promise::op_arrow(&raw const promise)),
            Promise::kPending,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == Promise::PromiseState::kPending");
        let _cmp =
            CmpEQImpl_Status_Status(Module::GetStatus(Local_Module::op_arrow(&raw const module)), Module::kEvaluated);
        rt::check!(_cmp, V8_Fatal, c"module->GetStatus() == Module::kEvaluated");
    }
}

pub static ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_test_info_() {
    *ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_776f);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateExecutionTopLevelAwaitAsync".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1033,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1033,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1033,
            ),
            unique_ptr_776f::release({
                *t_4.p() = __Cr_make_unique_a49c_712_fa49c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

impl ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo_Value) {
        Isolate::TerminateExecution(FunctionCallbackInfo_Value::GetIsolate(info));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_TestBody_Lambda {
    pub _empty: u8,
}

pub static async_leaf_module_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_async_leaf_module_global() { rt::at_exit(async_leaf_module_global.p()); }

pub static sync_leaf_module_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_sync_leaf_module_global() { rt::at_exit(sync_leaf_module_global.p()); }

pub static cycle_self_module_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_cycle_self_module_global() { rt::at_exit(cycle_self_module_global.p()); }

pub static cycle_one_module_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_cycle_one_module_global() { rt::at_exit(cycle_one_module_global.p()); }

pub static cycle_two_module_global: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_cycle_two_module_global() { rt::at_exit(cycle_two_module_global.p()); }

pub unsafe fn ResolveCallbackForIsGraphAsyncTopLevelAwait(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    let _cmp = CmpEQImpl_i32_i32(0, FixedArray::Length(Local_FixedArray::op_arrow(&raw const import_attributes)));
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    let isolate = Isolate::GetCurrent();
    if Value::StrictEquals(
        Local_String_::op_arrow(&raw const specifier) as *const Value,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./async_leaf.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            async_leaf_module_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local_String_::op_arrow(&raw const specifier) as *const Value,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./sync_leaf.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            sync_leaf_module_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local_String_::op_arrow(&raw const specifier) as *const Value,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./cycle_self.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            cycle_self_module_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local_String_::op_arrow(&raw const specifier) as *const Value,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./cycle_one.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            cycle_one_module_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    } else {
        rt::check!(
            Value::StrictEquals(
                Local_String_::op_arrow(&raw const specifier) as *const Value,
                Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    c"./cycle_two.js".as_ptr(),
                    new_string_type::kNormal,
                    -1
                )))
            ),
            V8_Fatal,
            c"specifier->StrictEquals( String::NewFromUtf8(isolate, \"./cycle_two.js\").ToLocalChecked())"
        );
        MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
            cycle_two_module_global.p() as *const PersistentBase_Module,
            isolate,
        ))
    }
}

pub unsafe fn ResolveCallbackForIsGraphAsyncTopLevelAwait_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal_Module {
    ResolveCallbackForIsGraphAsyncTopLevelAwait(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_IsGraphAsyncTopLevelAwait_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_IsGraphAsyncTopLevelAwait_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_IsGraphAsyncTopLevelAwait_Test),
    pub delete: unsafe fn(*mut ModuleTest_IsGraphAsyncTopLevelAwait_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_IsGraphAsyncTopLevelAwait_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_IsGraphAsyncTopLevelAwait_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_IsGraphAsyncTopLevelAwait_Test),
    pub Setup: unsafe fn(*mut ModuleTest_IsGraphAsyncTopLevelAwait_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_IsGraphAsyncTopLevelAwait_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_IsGraphAsyncTopLevelAwait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_IsGraphAsyncTopLevelAwait_Test_vtable {
        destroy: ModuleTest_IsGraphAsyncTopLevelAwait_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_IsGraphAsyncTopLevelAwait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_IsGraphAsyncTopLevelAwait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_IsGraphAsyncTopLevelAwait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_IsGraphAsyncTopLevelAwait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"await notExecuted();".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"async_leaf.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let async_leaf_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                async_leaf_module_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const async_leaf_module,
            );
            rt::check!(Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local_Module::op_arrow(&raw const async_leaf_module), TestWithContext::context(this as *const TestWithContext), Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain), None)), V8_Fatal, c"async_leaf_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            rt::check!(
                Module::IsGraphAsync(Local_Module::op_arrow(&raw const async_leaf_module)),
                V8_Fatal,
                c"async_leaf_module->IsGraphAsync()"
            );
        }
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"notExecuted();".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"sync_leaf.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            let sync_leaf_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                sync_leaf_module_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const sync_leaf_module,
            );
            rt::check!(Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local_Module::op_arrow(&raw const sync_leaf_module), TestWithContext::context(this as *const TestWithContext), Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain), None)), V8_Fatal, c"sync_leaf_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            rt::check!(
                !Module::IsGraphAsync(Local_Module::op_arrow(&raw const sync_leaf_module)),
                V8_Fatal,
                c"!sync_leaf_module->IsGraphAsync()"
            );
        }
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"import './async_leaf.js'".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"import_async.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()"
            );
            rt::check!(
                Module::IsGraphAsync(Local_Module::op_arrow(&raw const module)),
                V8_Fatal,
                c"module->IsGraphAsync()"
            );
        }
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"import './sync_leaf.js'".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"import_sync.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_4 = rt::guard(&raw mut source);
            let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()"
            );
            rt::check!(
                !Module::IsGraphAsync(Local_Module::op_arrow(&raw const module)),
                V8_Fatal,
                c"!module->IsGraphAsync()"
            );
        }
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import './cycle_self.js'\nimport './async_leaf.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"cycle_self.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_5 = rt::guard(&raw mut source);
            let cycle_self_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                cycle_self_module_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const cycle_self_module,
            );
            rt::check!(Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local_Module::op_arrow(&raw const cycle_self_module), TestWithContext::context(this as *const TestWithContext), Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain), None)), V8_Fatal, c"cycle_self_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            rt::check!(
                Module::IsGraphAsync(Local_Module::op_arrow(&raw const cycle_self_module)),
                V8_Fatal,
                c"cycle_self_module->IsGraphAsync()"
            );
        }
        {
            let source_text1 =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"import './cycle_two.js'".as_ptr());
            let origin1 = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"cycle_one.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source1 = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text1,
                &raw const origin1,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source1 = rt::guard(&raw mut source1);
            let cycle_one_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source1,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                cycle_one_module_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const cycle_one_module,
            );
            let source_text2 = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import './cycle_one.js'\nimport './async_leaf.js'".as_ptr(),
            );
            let origin2 = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"cycle_two.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source2 = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text2,
                &raw const origin2,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source2 = rt::guard(&raw mut source2);
            let cycle_two_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source2,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase_Module::Reset_Module(
                cycle_two_module_global.p() as *mut PersistentBase_Module,
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw const cycle_two_module,
            );
            rt::check!(Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local_Module::op_arrow(&raw const cycle_one_module), TestWithContext::context(this as *const TestWithContext), Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain), None)), V8_Fatal, c"cycle_one_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            rt::check!(
                Module::IsGraphAsync(Local_Module::op_arrow(&raw const cycle_one_module)),
                V8_Fatal,
                c"cycle_one_module->IsGraphAsync()"
            );
            rt::check!(
                Module::IsGraphAsync(Local_Module::op_arrow(&raw const cycle_two_module)),
                V8_Fatal,
                c"cycle_two_module->IsGraphAsync()"
            );
        }
        PersistentBase_Module::Reset(async_leaf_module_global.p() as *mut PersistentBase_Module);
        PersistentBase_Module::Reset(sync_leaf_module_global.p() as *mut PersistentBase_Module);
        PersistentBase_Module::Reset(cycle_self_module_global.p() as *mut PersistentBase_Module);
        PersistentBase_Module::Reset(cycle_one_module_global.p() as *mut PersistentBase_Module);
        PersistentBase_Module::Reset(cycle_two_module_global.p() as *mut PersistentBase_Module);
    }
}

pub static ModuleTest_IsGraphAsyncTopLevelAwait_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_IsGraphAsyncTopLevelAwait_Test_test_info_() {
    *ModuleTest_IsGraphAsyncTopLevelAwait_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_def0);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsGraphAsyncTopLevelAwait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1115,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1115,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1115,
            ),
            unique_ptr_def0::release({
                *t_4.p() = make_unique_b71d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_IsGraphAsyncTopLevelAwait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static resolve_source_return_object_invoked: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn ResolveSourceReturnObject(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Object {
    let isolate = Isolate::GetCurrent();
    rt::check!(!specifier.base.base.IsEmpty(), V8_Fatal, c"!specifier.IsEmpty()");
    let mut specifier_utf8 = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(&raw mut specifier_utf8, isolate, Local_Value::new_String_(specifier));
    let _specifier_utf8 = rt::guard(&raw mut specifier_utf8);
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"my-mod".as_ptr(), String__Utf8Value::op_deref(&raw mut specifier_utf8)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"my-mod\", *specifier_utf8)");
    let _cmp = CmpEQImpl_i32_i32(0, FixedArray::Length(Local_FixedArray::op_arrow(&raw const import_attributes)));
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    *resolve_source_return_object_invoked.p() = true;
    MaybeLocal_Object::new_Object(Object::New(isolate))
}

pub unsafe fn ResolveSourceReturnObject_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Object {
    ResolveSourceReturnObject(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_IsGraphAsyncImportSource_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_IsGraphAsyncImportSource_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_IsGraphAsyncImportSource_Test),
    pub delete: unsafe fn(*mut ModuleTest_IsGraphAsyncImportSource_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_IsGraphAsyncImportSource_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_IsGraphAsyncImportSource_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_IsGraphAsyncImportSource_Test),
    pub Setup: unsafe fn(*mut ModuleTest_IsGraphAsyncImportSource_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_IsGraphAsyncImportSource_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_IsGraphAsyncImportSource_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_IsGraphAsyncImportSource_Test_vtable {
        destroy: ModuleTest_IsGraphAsyncImportSource_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_IsGraphAsyncImportSource_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_IsGraphAsyncImportSource_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_IsGraphAsyncImportSource_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_IsGraphAsyncImportSource_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut f = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut f, &raw mut (*v8_flags.p()).js_source_phase_imports, true);
        let _f = rt::guard(&raw mut f);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let url = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"www.google.com".as_ptr());
        let source_text = v8_TestWithIsolate::NewString(
            this as *mut v8_TestWithIsolate,
            c"import source modSource from 'my-mod';".as_ptr(),
        );
        let mut origin = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin,
            Local_Value::new_String_(url),
            0,
            0,
            false,
            -1,
            Local_Value::new(),
            false,
            false,
            true,
            Local_Data::new(),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(!*resolve_source_return_object_invoked.p(), V8_Fatal, c"!resolve_source_return_object_invoked");
        rt::check!(Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local_Module::op_arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), ModuleTest_IsGraphAsyncImportSource_Test_TestBody_Lambda::to_fn(&ModuleTest_IsGraphAsyncImportSource_Test_TestBody_Lambda { _empty: 0 }), Some(ResolveSourceReturnObject_plain)).IsJust(), V8_Fatal, c"module ->InstantiateModule( context(), [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Module> { UNREACHABLE(); }, ResolveSourceReturnObject) .IsJust()");
        rt::check!(*resolve_source_return_object_invoked.p(), V8_Fatal, c"resolve_source_return_object_invoked");
        let _cmp = CmpEQImpl_bool_bool(Module::IsGraphAsync(Local_Module::op_arrow(&raw const module)), false);
        rt::check!(_cmp, V8_Fatal, c"module->IsGraphAsync() == false");
    }
}

pub static ModuleTest_IsGraphAsyncImportSource_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_IsGraphAsyncImportSource_Test_test_info_() {
    *ModuleTest_IsGraphAsyncImportSource_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8dca);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsGraphAsyncImportSource".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1239,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1239,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1239,
            ),
            unique_ptr_8dca::release({
                *t_4.p() = __Cr_make_unique_ce96_712_6ce96();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_IsGraphAsyncImportSource_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

impl ModuleTest_IsGraphAsyncImportSource_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        context: Local_Context,
        specifier: Local_String_,
        import_attributes: Local_FixedArray,
        referrer: Local_Module,
    ) -> MaybeLocal_Module {
        Self::call(std::ptr::null::<Self>(), context, specifier, import_attributes, referrer)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Module {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal_Module> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: Local_Context,
        specifier: Local_String_,
        import_attributes: Local_FixedArray,
        referrer: Local_Module,
    ) -> MaybeLocal_Module {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_IsGraphAsyncImportSource_Test_TestBody_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ResetGraphWithSourcePhaseImport_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ResetGraphWithSourcePhaseImport_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ResetGraphWithSourcePhaseImport_Test),
    pub delete: unsafe fn(*mut ModuleTest_ResetGraphWithSourcePhaseImport_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ResetGraphWithSourcePhaseImport_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ResetGraphWithSourcePhaseImport_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ResetGraphWithSourcePhaseImport_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_ResetGraphWithSourcePhaseImport_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ResetGraphWithSourcePhaseImport_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ResetGraphWithSourcePhaseImport_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ResetGraphWithSourcePhaseImport_Test_vtable {
        destroy: ModuleTest_ResetGraphWithSourcePhaseImport_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ResetGraphWithSourcePhaseImport_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ResetGraphWithSourcePhaseImport_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ResetGraphWithSourcePhaseImport_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ResetGraphWithSourcePhaseImport_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut f = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut f, &raw mut (*v8_flags.p()).js_source_phase_imports, true);
        let _f = rt::guard(&raw mut f);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        // A module with both a source phase import and an evaluation phase import.
        // The evaluation phase import will fail to resolve, triggering ResetGraph
        // which must safely skip the source phase entry.
        let url = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"www.google.com".as_ptr());
        let source_text = v8_TestWithIsolate::NewString(
            this as *mut v8_TestWithIsolate,
            c"import source modSource from 'source-mod';import val from 'eval-mod';".as_ptr(),
        );
        let mut origin = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin,
            Local_Value::new_String_(url),
            0,
            0,
            false,
            -1,
            Local_Value::new(),
            false,
            false,
            true,
            Local_Data::new(),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local_Module::op_arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be::to_fn(&local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be { _empty: 0 }), local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0::to_fn(&local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 { _empty: 0 })).IsNothing(), V8_Fatal, c"module ->InstantiateModule( context(), [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Module> { return {}; }, [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Object> { return Object::New(Isolate::GetCurrent()); }) .IsNothing()");
        let _cmp = CmpEQImpl_Status_Status(
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            Module::kUninstantiated,
        );
        rt::check!(_cmp, V8_Fatal, c"module->GetStatus() == Module::kUninstantiated");
    }
}

pub static ModuleTest_ResetGraphWithSourcePhaseImport_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ResetGraphWithSourcePhaseImport_Test_test_info_() {
    *ModuleTest_ResetGraphWithSourcePhaseImport_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4cff_d4cff);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResetGraphWithSourcePhaseImport".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1279,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1279,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1279,
            ),
            __Cr_unique_ptr_4cff_d4cff::release({
                *t_4.p() = make_unique_371b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ResetGraphWithSourcePhaseImport_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be {
    #[inline]
    pub unsafe fn __invoke(
        context: Local_Context,
        specifier: Local_String_,
        import_attributes: Local_FixedArray,
        referrer: Local_Module,
    ) -> MaybeLocal_Module {
        Self::call(std::ptr::null::<Self>(), context, specifier, import_attributes, referrer)
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local_Context,
        specifier: Local_String_,
        import_attributes: Local_FixedArray,
        referrer: Local_Module,
    ) -> MaybeLocal_Object {
        Self::call(std::ptr::null::<Self>(), context, specifier, import_attributes, referrer)
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be {
    pub unsafe fn __invoke_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Module {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 {
    pub unsafe fn __invoke_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Object {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal_Module> {
        Some(Self::__invoke_plain)
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal_Object> {
        Some(Self::__invoke_plain)
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: Local_Context,
        specifier: Local_String_,
        import_attributes: Local_FixedArray,
        referrer: Local_Module,
    ) -> MaybeLocal_Module {
        MaybeLocal_Module::new()
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: Local_Context,
        specifier: Local_String_,
        import_attributes: Local_FixedArray,
        referrer: Local_Module,
    ) -> MaybeLocal_Object {
        MaybeLocal_Object::new_Object(Object::New(Isolate::GetCurrent()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_HasTopLevelAwait_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_HasTopLevelAwait_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_HasTopLevelAwait_Test),
    pub delete: unsafe fn(*mut ModuleTest_HasTopLevelAwait_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_HasTopLevelAwait_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_HasTopLevelAwait_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_HasTopLevelAwait_Test),
    pub Setup: unsafe fn(*mut ModuleTest_HasTopLevelAwait_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_HasTopLevelAwait_Test_VTABLE: rt::Const<(rt::VTable<ModuleTest_HasTopLevelAwait_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleTest_HasTopLevelAwait_Test_vtable {
            destroy: ModuleTest_HasTopLevelAwait_Test::dtor,
            delete: |p0| unsafe {
                ModuleTest_HasTopLevelAwait_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ModuleTest_HasTopLevelAwait_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ModuleTest_HasTopLevelAwait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_HasTopLevelAwait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"await notExecuted();".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"async_leaf.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let async_leaf_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                Module::HasTopLevelAwait(Local_Module::op_arrow(&raw const async_leaf_module)),
                V8_Fatal,
                c"async_leaf_module->HasTopLevelAwait()"
            );
        }
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"notExecuted();".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"sync_leaf.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            let sync_leaf_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                !Module::HasTopLevelAwait(Local_Module::op_arrow(&raw const sync_leaf_module)),
                V8_Fatal,
                c"!sync_leaf_module->HasTopLevelAwait()"
            );
        }
    }
}

pub static ModuleTest_HasTopLevelAwait_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_HasTopLevelAwait_Test_test_info_() {
    *ModuleTest_HasTopLevelAwait_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1316);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HasTopLevelAwait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1323,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1323,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1323,
            ),
            unique_ptr_1316::release({
                *t_4.p() = __Cr_make_unique_bdf9_712_abdf9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_HasTopLevelAwait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test),
    pub delete: unsafe fn(*mut ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test_vtable {
        destroy: ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This test relies on v8::Module::Evaluate _not_ performing a microtask
        // checkpoint.
        Isolate::SetMicrotasksPolicy(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            microtasks_policy::kExplicit,
        );
        let source_text = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"await 0;".as_ptr());
        let origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"async_leaf.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let async_leaf_module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const async_leaf_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == async_leaf_module->GetStatus()");
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const async_leaf_module),
                TestWithContext::context(this as *const TestWithContext),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"async_leaf_module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const async_leaf_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == async_leaf_module->GetStatus()");
        let promise1 = Local_Promise::Cast_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const async_leaf_module),
            TestWithContext::context(this as *const TestWithContext),
        )));
        let _cmp = CmpEQImpl_Status_Status(
            Module::kEvaluated,
            Module::GetStatus(Local_Module::op_arrow(&raw const async_leaf_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == async_leaf_module->GetStatus()");
        let promise2 = Local_Promise::Cast_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const async_leaf_module),
            TestWithContext::context(this as *const TestWithContext),
        )));
        let _cmp = CmpEQImpl_c775(&raw const promise1, &raw const promise2);
        rt::check!(_cmp, V8_Fatal, c"promise1 == promise2");
        Isolate::PerformMicrotaskCheckpoint(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _cmp = CmpEQImpl_PromiseState_PromiseState(
            Promise::kFulfilled,
            Promise::State(Local_Promise::op_arrow(&raw const promise1)),
        );
        rt::check!(_cmp, V8_Fatal, c"v8::Promise::kFulfilled == promise1->State()");
    }
}

pub static ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test_test_info_() {
    *ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_759c);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsyncEvaluatingInEvaluateEntryPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1344,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1344,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1344,
            ),
            unique_ptr_759c::release({
                *t_4.p() = make_unique_403c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

// Test data for index-based module resolution
pub static index_modules_global: rt::Global<vector_Global_Module> = rt::Global::zeroed();

pub unsafe fn start_index_modules_global() { rt::at_exit(index_modules_global.p()); }

pub unsafe fn ResolveModuleByIndexCallback(
    context: Local_Context,
    module_request_index: usize,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    let isolate = Isolate::GetCurrent();
    let _cmp = CmpLEImpl_usize_usize(module_request_index, vector_Global_Module::size(index_modules_global.p()));
    rt::check!(_cmp, V8_Fatal, c"module_request_index <= index_modules_global.size()");
    MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
        vector_Global_Module::op_index(index_modules_global.p(), module_request_index) as *const PersistentBase_Module,
        isolate,
    ))
}

pub unsafe fn ResolveModuleByIndexCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal_Module {
    ResolveModuleByIndexCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

pub unsafe fn ResolveSourceByIndexUnreachableCallback(
    context: Local_Context,
    module_request_index: usize,
    referrer: Local_Module,
) -> MaybeLocal_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ResolveSourceByIndexUnreachableCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal_Object {
    ResolveSourceByIndexUnreachableCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndex_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndex_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndex_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndex_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndex_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndex_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndex_Test),
    pub Setup: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleInstantiationByIndex_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleInstantiationByIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleInstantiationByIndex_Test_vtable {
        destroy: ModuleTest_ModuleInstantiationByIndex_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleInstantiationByIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleInstantiationByIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleInstantiationByIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationByIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let mut module = Local_Module::new();
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import { x } from './dep1.js';\nexport { y } from './dep2.js';\nexport const z = x;\n".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"main.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local_Module::op_arrow(&raw const module));
            let _cmp = CmpEQImpl_i32_i32(2, FixedArray::Length(Local_FixedArray::op_arrow(&raw const module_requests)));
            rt::check!(_cmp, V8_Fatal, c"2 == module_requests->Length()");
            // Verify the requests are in expected order
            let module_request_0: Local_ModuleRequest =
                FixedArray::Get(Local_FixedArray::op_arrow(&raw const module_requests), 0).As_ModuleRequest();
            rt::check!(
                Value::StrictEquals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"./dep1.js".as_ptr()
                    )) as *const Value,
                    Local_Value::new_String_(ModuleRequest::GetSpecifier(Local_ModuleRequest::op_arrow(
                        &raw const module_request_0
                    )))
                ),
                V8_Fatal,
                c"NewString(\"./dep1.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let module_request_1: Local_ModuleRequest =
                FixedArray::Get(Local_FixedArray::op_arrow(&raw const module_requests), 1).As_ModuleRequest();
            rt::check!(
                Value::StrictEquals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"./dep2.js".as_ptr()
                    )) as *const Value,
                    Local_Value::new_String_(ModuleRequest::GetSpecifier(Local_ModuleRequest::op_arrow(
                        &raw const module_request_1
                    )))
                ),
                V8_Fatal,
                c"NewString(\"./dep2.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
        }
        // Create dependency modules to be resolved by index
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"export const x = 42;".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"dep1.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            let mut dep1 = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            vector_Global_Module::emplace_back_Isolate_ptr_Local_Module_ref(
                index_modules_global.p(),
                &mut v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut dep1,
            );
        }
        {
            let source_text =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"export const y = 24;".as_ptr());
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"dep2.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            let mut dep2 = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            vector_Global_Module::emplace_back_Isolate_ptr_Local_Module_ref(
                index_modules_global.p(),
                &mut v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut dep2,
            );
        }
        rt::check!(Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(Local_Module::op_arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(ResolveModuleByIndexCallback_plain), Some(ResolveSourceByIndexUnreachableCallback_plain))), V8_Fatal, c"module ->InstantiateModule(context(), ResolveModuleByIndexCallback, ResolveSourceByIndexUnreachableCallback) .FromJust()");
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        // Verify evaluation works
        let mut result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp =
            CmpEQImpl_Status_Status(Module::kEvaluated, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise = Local_Promise::Cast_Value(MaybeLocal_Value::ToLocalChecked(&raw mut result));
        let _cmp = CmpEQImpl_PromiseState_PromiseState(
            Promise::State(Local_Promise::op_arrow(&raw const promise)),
            Promise::kFulfilled,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        let _cmp = CmpEQImpl_i32_i32(
            42,
            Maybe_i32::ToChecked(&Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(
                        &Module::GetModuleNamespace(
                            Local_Module::op_arrow(&raw const module),
                            module_import_phase::kEvaluation,
                        )
                        .As_Object(),
                    ),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"z".as_ptr(),
                    )),
                ))),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"42 == module->GetModuleNamespace() .As<v8::Object>() ->Get(context(), NewString(\"z\")) .ToLocalChecked() ->Int32Value(context()) .ToChecked()");
        let _cmp = CmpEQImpl_i32_i32(
            24,
            Maybe_i32::ToChecked(&Value::Int32Value(
                Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(
                        &Module::GetModuleNamespace(
                            Local_Module::op_arrow(&raw const module),
                            module_import_phase::kEvaluation,
                        )
                        .As_Object(),
                    ),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"y".as_ptr(),
                    )),
                ))),
                TestWithContext::context(this as *const TestWithContext),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"24 == module->GetModuleNamespace() .As<v8::Object>() ->Get(context(), NewString(\"y\")) .ToLocalChecked() ->Int32Value(context()) .ToChecked()");
        // Clean up
        for mod_ in rt::each(
            vector_Global_Module::begin(index_modules_global.p()).__i_,
            vector_Global_Module::end(index_modules_global.p()).__i_,
        ) {
            PersistentBase_Module::Reset(mod_ as *mut PersistentBase_Module);
        }
        vector_Global_Module::clear(index_modules_global.p());
    }
}

pub static ModuleTest_ModuleInstantiationByIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationByIndex_Test_test_info_() {
    *ModuleTest_ModuleInstantiationByIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc99);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleInstantiationByIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1389,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1389,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1389,
            ),
            unique_ptr_cc99::release({
                *t_4.p() = make_unique_eeda();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationByIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static resolve_module_by_index_failure_called: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn ResolveModuleByIndexFailureCallback(
    context: Local_Context,
    module_request_index: usize,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    rt::check!(!*resolve_module_by_index_failure_called.p(), V8_Fatal, c"!resolve_module_by_index_failure_called");
    *resolve_module_by_index_failure_called.p() = true;
    let isolate = Isolate::GetCurrent();
    let mut message = rt::room!(string);
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"module ".as_ptr(), {
            to_string_usize(t_2.p(), module_request_index);
            t_2.live()
        });
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut message,
            t_1.live(),
            c" not found".as_ptr(),
        );
    }
    let _message = rt::guard(&raw mut message);
    Isolate::ThrowException(
        isolate,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            string::c_str(&raw const message),
            new_string_type::kNormal,
            -1,
        ))),
    );
    MaybeLocal_Module::new()
}

pub unsafe fn ResolveModuleByIndexFailureCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal_Module {
    ResolveModuleByIndexFailureCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndexFailure_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndexFailure_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexFailure_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexFailure_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexFailure_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexFailure_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexFailure_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexFailure_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleInstantiationByIndexFailure_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleInstantiationByIndexFailure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleInstantiationByIndexFailure_Test_vtable {
        destroy: ModuleTest_ModuleInstantiationByIndexFailure_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleInstantiationByIndexFailure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleInstantiationByIndexFailure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleInstantiationByIndexFailure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationByIndexFailure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let mut module = Local_Module::new();
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import './dep1.js';\nimport './dep2.js';\nimport './dep3.js';".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"main.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local_Module::op_arrow(&raw const module));
            let _cmp = CmpEQImpl_i32_i32(3, FixedArray::Length(Local_FixedArray::op_arrow(&raw const module_requests)));
            rt::check!(_cmp, V8_Fatal, c"3 == module_requests->Length()");
        }
        // Instantiation should fail and the callback should only be called once.
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch = rt::guard(&raw mut inner_try_catch);
            rt::check!(Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(Local_Module::op_arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(ResolveModuleByIndexFailureCallback_plain), Some(ResolveSourceByIndexUnreachableCallback_plain)).IsNothing(), V8_Fatal, c"module ->InstantiateModule(context(), ResolveModuleByIndexFailureCallback, ResolveSourceByIndexUnreachableCallback) .IsNothing()");
            rt::check!(TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&TryCatch::Exception(&raw const inner_try_catch)),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"module 0 not found".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals( NewString(\"module 0 not found\"))"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleInstantiationByIndexFailure_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationByIndexFailure_Test_test_info_() {
    *ModuleTest_ModuleInstantiationByIndexFailure_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fda5);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleInstantiationByIndexFailure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1486,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1486,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1486,
            ),
            unique_ptr_fda5::release({
                *t_4.p() = make_unique_df3a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationByIndexFailure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static resolve_source_by_index_failure_called: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn ResolveSourceByIndexFailureCallback(
    context: Local_Context,
    module_request_index: usize,
    referrer: Local_Module,
) -> MaybeLocal_Object {
    rt::check!(!*resolve_source_by_index_failure_called.p(), V8_Fatal, c"!resolve_source_by_index_failure_called");
    *resolve_source_by_index_failure_called.p() = true;
    let isolate = Isolate::GetCurrent();
    let mut message = rt::room!(string);
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"module source ".as_ptr(), {
            to_string_usize(t_2.p(), module_request_index);
            t_2.live()
        });
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut message,
            t_1.live(),
            c" not found".as_ptr(),
        );
    }
    let _message = rt::guard(&raw mut message);
    Isolate::ThrowException(
        isolate,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            string::c_str(&raw const message),
            new_string_type::kNormal,
            -1,
        ))),
    );
    MaybeLocal_Object::new()
}

pub unsafe fn ResolveSourceByIndexFailureCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal_Object {
    ResolveSourceByIndexFailureCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

pub unsafe fn ResolveModuleByIndexUnreachableCallback(
    context: Local_Context,
    module_request_index: usize,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ResolveModuleByIndexUnreachableCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal_Module {
    ResolveModuleByIndexUnreachableCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test),
    pub Setup: unsafe fn(
        *mut ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test_vtable {
        destroy: ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let prev_import_attributes: bool = (*v8_flags.p()).js_source_phase_imports.to_bool();
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).js_source_phase_imports, true);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let mut module = Local_Module::new();
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import source mod from './foo.wasm;'\nexport { mod };\n".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"main.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local_Module::op_arrow(&raw const module));
            let _cmp = CmpEQImpl_i32_i32(1, FixedArray::Length(Local_FixedArray::op_arrow(&raw const module_requests)));
            rt::check!(_cmp, V8_Fatal, c"1 == module_requests->Length()");
        }
        // Instantiation should fail and the callback should only be called once.
        {
            let mut inner_try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut inner_try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _inner_try_catch = rt::guard(&raw mut inner_try_catch);
            rt::check!(Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(Local_Module::op_arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(ResolveModuleByIndexUnreachableCallback_plain), Some(ResolveSourceByIndexFailureCallback_plain)).IsNothing(), V8_Fatal, c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback, ResolveSourceByIndexFailureCallback) .IsNothing()");
            rt::check!(TryCatch::HasCaught(&raw const inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local_Value::op_arrow(&TryCatch::Exception(&raw const inner_try_catch)),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"module source 0 not found".as_ptr()
                    ))
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals( NewString(\"module source 0 not found\"))"
            );
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).js_source_phase_imports, prev_import_attributes);
    }
}

pub static ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test_test_info_() {
    *ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7fc9);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleInstantiationByIndexWithSourceFaliure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1543,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1543,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1543,
            ),
            unique_ptr_7fc9::release({
                *t_4.p() = make_unique_fbe7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

// The bytes of a minimal WebAssembly module.
pub static kMinimalWasmModuleBytes: rt::Const<[u8; 8]> = rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);

pub static resolve_source_by_index_called: rt::Global<bool> = rt::Global::new(false);

pub static wasm_module_global: rt::Global<Global_Object> = rt::Global::zeroed();

pub unsafe fn start_wasm_module_global() { rt::at_exit(wasm_module_global.p()); }

pub unsafe fn ResolveSourceByIndexCallback(
    context: Local_Context,
    module_request_index: usize,
    referrer: Local_Module,
) -> MaybeLocal_Object {
    rt::check!(!*resolve_source_by_index_called.p(), V8_Fatal, c"!resolve_source_by_index_called");
    *resolve_source_by_index_called.p() = true;
    let isolate = Isolate::GetCurrent();
    MaybeLocal_Object::new_Object(PersistentBase_Object::Get(
        wasm_module_global.p() as *const PersistentBase_Object,
        isolate,
    ))
}

pub unsafe fn ResolveSourceByIndexCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal_Object {
    ResolveSourceByIndexCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndexWithSource_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndexWithSource_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSource_Test),
    pub delete: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSource_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSource_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSource_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSource_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_ModuleInstantiationByIndexWithSource_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ModuleInstantiationByIndexWithSource_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ModuleInstantiationByIndexWithSource_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ModuleInstantiationByIndexWithSource_Test_vtable {
        destroy: ModuleTest_ModuleInstantiationByIndexWithSource_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ModuleInstantiationByIndexWithSource_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ModuleInstantiationByIndexWithSource_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ModuleInstantiationByIndexWithSource_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationByIndexWithSource_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let prev_import_attributes: bool = (*v8_flags.p()).js_source_phase_imports.to_bool();
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).js_source_phase_imports, true);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let mut module = Local_Module::new();
        {
            let source_text = v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"import source mod from './foo.wasm';\nexport { mod };\n".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"main.js".as_ptr(),
                )),
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = CmpEQImpl_Status_Status(
                Module::kUninstantiated,
                Module::GetStatus(Local_Module::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local_Module::op_arrow(&raw const module));
            let _cmp = CmpEQImpl_i32_i32(1, FixedArray::Length(Local_FixedArray::op_arrow(&raw const module_requests)));
            rt::check!(_cmp, V8_Fatal, c"1 == module_requests->Length()");
            let module_request_0: Local_ModuleRequest =
                FixedArray::Get(Local_FixedArray::op_arrow(&raw const module_requests), 0).As_ModuleRequest();
            rt::check!(
                Value::StrictEquals(
                    Local_String_::op_arrow(&v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"./foo.wasm".as_ptr()
                    )) as *const Value,
                    Local_Value::new_String_(ModuleRequest::GetSpecifier(Local_ModuleRequest::op_arrow(
                        &raw const module_request_0
                    )))
                ),
                V8_Fatal,
                c"NewString(\"./foo.wasm\") ->StrictEquals(module_request_0->GetSpecifier())"
            );
            let _cmp = CmpEQImpl_c72d(
                module_import_phase::kSource,
                ModuleRequest::GetPhase(Local_ModuleRequest::op_arrow(&raw const module_request_0)),
            );
            rt::check!(_cmp, V8_Fatal, c"v8::ModuleImportPhase::kSource == module_request_0->GetPhase()");
        }
        let wasm_module = MaybeLocal_WasmModuleObject::ToLocalChecked(&mut WasmModuleObject::Compile(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            span_const_u8::new_8(kMinimalWasmModuleBytes.p()),
        ));
        PersistentBase_Object::Reset_WasmModuleObject(
            wasm_module_global.p() as *mut PersistentBase_Object,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw const wasm_module,
        );
        rt::check!(Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(Local_Module::op_arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(ResolveModuleByIndexUnreachableCallback_plain), Some(ResolveSourceByIndexCallback_plain))), V8_Fatal, c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback, ResolveSourceByIndexCallback) .FromJust()");
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        // Verify evaluation works
        let mut result = MaybeLocal_Value::new_Promise_MaybeLocal_Promise(Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp =
            CmpEQImpl_Status_Status(Module::kEvaluated, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise = Local_Promise::Cast_Value(MaybeLocal_Value::ToLocalChecked(&raw mut result));
        let _cmp = CmpEQImpl_PromiseState_PromiseState(
            Promise::State(Local_Promise::op_arrow(&raw const promise)),
            Promise::kFulfilled,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
        rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        let mod_ = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(
                &Module::GetModuleNamespace(
                    Local_Module::op_arrow(&raw const module),
                    module_import_phase::kEvaluation,
                )
                .As_Object(),
            ),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"mod".as_ptr())),
        ));
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&raw const mod_),
                Local_Value::new_Object(PersistentBase_Object::Get(
                    wasm_module_global.p() as *const PersistentBase_Object,
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)
                ))
            ),
            V8_Fatal,
            c"mod->StrictEquals(wasm_module_global.Get(isolate()))"
        );
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).js_source_phase_imports, prev_import_attributes);
        PersistentBase_Object::Reset(wasm_module_global.p() as *mut PersistentBase_Object);
    }
}

pub static ModuleTest_ModuleInstantiationByIndexWithSource_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationByIndexWithSource_Test_test_info_() {
    *ModuleTest_ModuleInstantiationByIndexWithSource_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c9d9);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleInstantiationByIndexWithSource".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1599,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1599,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1599,
            ),
            unique_ptr_c9d9::release({
                *t_4.p() = make_unique_9f72();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationByIndexWithSource_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SourceTextModuleGetResourceName_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SourceTextModuleGetResourceName_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceName_Test),
    pub delete: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceName_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceName_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceName_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceName_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_SourceTextModuleGetResourceName_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_SourceTextModuleGetResourceName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_SourceTextModuleGetResourceName_Test_vtable {
        destroy: ModuleTest_SourceTextModuleGetResourceName_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_SourceTextModuleGetResourceName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_SourceTextModuleGetResourceName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_SourceTextModuleGetResourceName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SourceTextModuleGetResourceName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let resource_name = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"test-module.js".as_ptr());
        let source_text =
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"export const x = 42;".as_ptr());
        let origin = ModuleOrigin(
            Local_Value::new_String_(resource_name),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp =
            CmpEQImpl_Status_Status(Module::kEvaluated, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static ModuleTest_SourceTextModuleGetResourceName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_SourceTextModuleGetResourceName_Test_test_info_() {
    *ModuleTest_SourceTextModuleGetResourceName_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b753);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SourceTextModuleGetResourceName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1659,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1659,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1659,
            ),
            unique_ptr_b753::release({
                *t_4.p() = make_unique_1a13();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SourceTextModuleGetResourceName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SourceTextModuleGetResourceNameNonString_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SourceTextModuleGetResourceNameNonString_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameNonString_Test),
    pub delete: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameNonString_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameNonString_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameNonString_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameNonString_Test),
    pub Setup: unsafe fn(
        *mut ModuleTest_SourceTextModuleGetResourceNameNonString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_SourceTextModuleGetResourceNameNonString_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_SourceTextModuleGetResourceNameNonString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_SourceTextModuleGetResourceNameNonString_Test_vtable {
        destroy: ModuleTest_SourceTextModuleGetResourceNameNonString_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_SourceTextModuleGetResourceNameNonString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_SourceTextModuleGetResourceNameNonString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_SourceTextModuleGetResourceNameNonString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SourceTextModuleGetResourceNameNonString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let resource_name =
            Local_Value::new_Primitive(Undefined(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let source_text =
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"export const x = 42;".as_ptr());
        let origin = ModuleOrigin(resource_name, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                resource_name
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                resource_name
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp =
            CmpEQImpl_Status_Status(Module::kEvaluated, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                resource_name
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static ModuleTest_SourceTextModuleGetResourceNameNonString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_SourceTextModuleGetResourceNameNonString_Test_test_info_() {
    *ModuleTest_SourceTextModuleGetResourceNameNonString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ac8);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SourceTextModuleGetResourceNameNonString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1685,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1685,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1685,
            ),
            unique_ptr_4ac8::release({
                *t_4.p() = __Cr_make_unique_0b2f_712_70b2f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SourceTextModuleGetResourceNameNonString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SourceTextModuleGetResourceNameInError_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SourceTextModuleGetResourceNameInError_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameInError_Test),
    pub delete: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameInError_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameInError_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameInError_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_SourceTextModuleGetResourceNameInError_Test),
    pub Setup: unsafe fn(
        *mut ModuleTest_SourceTextModuleGetResourceNameInError_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_SourceTextModuleGetResourceNameInError_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_SourceTextModuleGetResourceNameInError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_SourceTextModuleGetResourceNameInError_Test_vtable {
        destroy: ModuleTest_SourceTextModuleGetResourceNameInError_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_SourceTextModuleGetResourceNameInError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_SourceTextModuleGetResourceNameInError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_SourceTextModuleGetResourceNameInError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SourceTextModuleGetResourceNameInError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let resource_name = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"test-module.js".as_ptr());
        let source_text = v8_TestWithIsolate::NewString(
            this as *mut v8_TestWithIsolate,
            c"throw new Error('module error');".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local_Value::new_String_(resource_name),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp =
            CmpEQImpl_Status_Status(Module::kErrored, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static ModuleTest_SourceTextModuleGetResourceNameInError_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_SourceTextModuleGetResourceNameInError_Test_test_info_() {
    *ModuleTest_SourceTextModuleGetResourceNameInError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_03e6);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SourceTextModuleGetResourceNameInError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1711,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1711,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1711,
            ),
            unique_ptr_03e6::release({
                *t_4.p() = make_unique_b05f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SourceTextModuleGetResourceNameInError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SyntheticModuleGetResourceName_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SyntheticModuleGetResourceName_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceName_Test),
    pub delete: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceName_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceName_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceName_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceName_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_SyntheticModuleGetResourceName_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_SyntheticModuleGetResourceName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_SyntheticModuleGetResourceName_Test_vtable {
        destroy: ModuleTest_SyntheticModuleGetResourceName_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_SyntheticModuleGetResourceName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_SyntheticModuleGetResourceName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_SyntheticModuleGetResourceName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SyntheticModuleGetResourceName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let resource_name =
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"synthetic-module".as_ptr());
        let module = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            resource_name,
            &span_const_Local_String_::new(),
            ModuleTest_SyntheticModuleGetResourceName_Test_TestBody_Lambda::to_fn(
                &ModuleTest_SyntheticModuleGetResourceName_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local_Data::new(),
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp =
            CmpEQImpl_Status_Status(Module::kEvaluated, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static ModuleTest_SyntheticModuleGetResourceName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_SyntheticModuleGetResourceName_Test_test_info_() {
    *ModuleTest_SyntheticModuleGetResourceName_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aebb);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SyntheticModuleGetResourceName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1736,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1736,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1736,
            ),
            unique_ptr_aebb::release({
                *t_4.p() = make_unique_edae();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SyntheticModuleGetResourceName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

impl ModuleTest_SyntheticModuleGetResourceName_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        Self::call(std::ptr::null::<Self>(), context, module)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize) -> MaybeLocal_Promise {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize) -> MaybeLocal_Promise> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        // Do nothing.
        let resolver = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(context));
        Maybe_bool::ToChecked(&Promise_Resolver::Resolve(
            Local_Resolver::op_arrow(&raw const resolver),
            context,
            Local_Value::new_Primitive(Undefined(Isolate::GetCurrent())),
        ));
        MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const resolver)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SyntheticModuleGetResourceName_Test_TestBody_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SyntheticModuleGetResourceNameInError_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SyntheticModuleGetResourceNameInError_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceNameInError_Test),
    pub delete: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceNameInError_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceNameInError_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceNameInError_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_SyntheticModuleGetResourceNameInError_Test),
    pub Setup: unsafe fn(
        *mut ModuleTest_SyntheticModuleGetResourceNameInError_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_SyntheticModuleGetResourceNameInError_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_SyntheticModuleGetResourceNameInError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_SyntheticModuleGetResourceNameInError_Test_vtable {
        destroy: ModuleTest_SyntheticModuleGetResourceNameInError_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_SyntheticModuleGetResourceNameInError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_SyntheticModuleGetResourceNameInError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_SyntheticModuleGetResourceNameInError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SyntheticModuleGetResourceNameInError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let resource_name =
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"synthetic-module".as_ptr());
        let module = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            resource_name,
            &span_const_Local_String_::new(),
            ModuleTest_SyntheticModuleGetResourceNameInError_Test_TestBody_Lambda::to_fn(
                &ModuleTest_SyntheticModuleGetResourceNameInError_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local_Data::new(),
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kUninstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = CmpEQImpl_Status_Status(
            Module::kInstantiated,
            Module::GetStatus(Local_Module::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        rt::check!(
            Module::Evaluate(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext)
            )
            .IsEmpty(),
            V8_Fatal,
            c"module->Evaluate(context()).IsEmpty()"
        );
        let _cmp =
            CmpEQImpl_Status_Status(Module::kErrored, Module::GetStatus(Local_Module::op_arrow(&raw const module)));
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local_Value::op_arrow(&Module::GetResourceName(Local_Module::op_arrow(&raw const module))),
                Local_Value::new_String_(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static ModuleTest_SyntheticModuleGetResourceNameInError_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_SyntheticModuleGetResourceNameInError_Test_test_info_() {
    *ModuleTest_SyntheticModuleGetResourceNameInError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d37);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SyntheticModuleGetResourceNameInError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1766,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1766,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1766,
            ),
            unique_ptr_3d37::release({
                *t_4.p() = make_unique_a745();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SyntheticModuleGetResourceNameInError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

impl ModuleTest_SyntheticModuleGetResourceNameInError_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        Self::call(std::ptr::null::<Self>(), context, module)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize) -> MaybeLocal_Promise {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize) -> MaybeLocal_Promise> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        // Throw an error.
        let isolate = Isolate::GetCurrent();
        Isolate::ThrowException(
            isolate,
            Local_Value::new_String_(String_::NewFromUtf8Literal_23(
                isolate,
                c"synthetic module error".as_ptr() as *const [i8; 23],
                new_string_type::kNormal,
            )),
        );
        MaybeLocal_Promise::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SyntheticModuleGetResourceNameInError_Test_TestBody_Lambda {
    pub _empty: u8,
}

pub static global_use_counts: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn MockUseCounterCallback(isolate: *mut Isolate, feature: Isolate_UseCounterFeature) {
    let p_1 = (*global_use_counts.p()).offset(feature as isize);
    *p_1 = (*p_1).wrapping_add(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ExportStarMissingDefaultUseCounter_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ExportStarMissingDefaultUseCounter_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ExportStarMissingDefaultUseCounter_Test),
    pub delete: unsafe fn(*mut ModuleTest_ExportStarMissingDefaultUseCounter_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ExportStarMissingDefaultUseCounter_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ExportStarMissingDefaultUseCounter_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ExportStarMissingDefaultUseCounter_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_ExportStarMissingDefaultUseCounter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ExportStarMissingDefaultUseCounter_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ExportStarMissingDefaultUseCounter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ExportStarMissingDefaultUseCounter_Test_vtable {
        destroy: ModuleTest_ExportStarMissingDefaultUseCounter_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ExportStarMissingDefaultUseCounter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ExportStarMissingDefaultUseCounter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ExportStarMissingDefaultUseCounter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ExportStarMissingDefaultUseCounter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut use_counts: [i32; 193] = [0; 193];
        *global_use_counts.p() = &raw mut use_counts as *mut i32;
        Isolate::SetUseCounterCallback(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(MockUseCounterCallback),
        );
        let Namespace = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810 { this_: this };
        let Get = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822 { this_: this };
        let star = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export * from 'export default 1; export const a = 2;';".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    star,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(star, \"default\")->IsUndefined()"
        );
        let _cmp = CmpEQImpl_i32_i32(1, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[kCounter]");
        // Non-default export
        use_counts[187] = 0;
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    star,
                    c"missing".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(star, \"missing\")->IsUndefined()"
        );
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // Explicit default export
        use_counts[187] = 0;
        let own_default = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export * from 'export default 1;'; export default 2;".as_ptr(),
        );
        rt::check!(
            !Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    own_default,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"!Get(own_default, \"default\")->IsUndefined()"
        );
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // No `export * from`
        use_counts[187] = 0;
        let no_star = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export const a = 1;".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    no_star,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(no_star, \"default\")->IsUndefined()"
        );
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // `export * as ns from` is not `export * from`
        use_counts[187] = 0;
        let star_as = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export * as ns from 'export default 1;';".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    star_as,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(star_as, \"default\")->IsUndefined()"
        );
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // `export {a} from` is not `export * from`
        use_counts[187] = 0;
        let indirect = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export {a} from 'export const a = 1;';".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    indirect,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(indirect, \"default\")->IsUndefined()"
        );
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // A synthetic module (e.g. a JSON module) has no `export * from`.
        use_counts[187] = 0;
        let synthetic = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"synthetic".as_ptr()),
            &span_const_Local_String_::new(),
            ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1865::to_fn(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1865 { _empty: 0 },
            ),
            Local_Data::new(),
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local_Module::op_arrow(&raw const synthetic),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"synthetic ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const synthetic),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let synthetic_ns = MaybeLocal_Object::ToLocalChecked(&mut Value::ToObject(
            Local_Value::op_arrow(&Module::GetModuleNamespace(
                Local_Module::op_arrow(&raw const synthetic),
                module_import_phase::kEvaluation,
            )),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    synthetic_ns,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(synthetic_ns, \"default\")->IsUndefined()"
        );
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // `ns.default` access in the module code itself
        use_counts[187] = 0;
        let direct = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"import * as ns from 'export * from \"export default 1;\";';export const result = ns.default;".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    direct,
                    c"result".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(direct, \"result\")->IsUndefined()"
        );
        let _cmp = CmpEQImpl_i32_i32(1, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[kCounter]");
        // Computed property access
        use_counts[187] = 0;
        let computed = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"import * as ns from 'export * from \"export default 1;\";';export const result = ns['defa' + 'ult'];"
                .as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    computed,
                    c"result".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(computed, \"result\")->IsUndefined()"
        );
        let _cmp = CmpLEImpl_i32_i32(1, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"1 <= use_counts[kCounter]");
        // `"default" in`
        use_counts[187] = 0;
        let has = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"import * as ns from 'export * from \"export default 1;\";';export const result = 'default' in ns;"
                .as_ptr(),
        );
        rt::check!(
            Value::IsFalse(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    has,
                    c"result".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(has, \"result\")->IsFalse()"
        );
        let _cmp = CmpLEImpl_i32_i32(1, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"1 <= use_counts[kCounter]");
        // `"other" in`
        use_counts[187] = 0;
        let has_other = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"import * as ns from 'export * from \"export default 1;\";';export const result = 'missing' in ns;"
                .as_ptr(),
        );
        rt::check!(
            Value::IsFalse(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    has_other,
                    c"result".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(has_other, \"result\")->IsFalse()"
        );
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // `"default" in` but with no `export * from`
        use_counts[187] = 0;
        let has_no_star = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"import * as ns from 'export const a = 1;';export const result = 'default' in ns;".as_ptr(),
        );
        rt::check!(
            Value::IsFalse(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    has_no_star,
                    c"result".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(has_no_star, \"result\")->IsFalse()"
        );
        let _cmp = CmpEQImpl_i32_i32(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // On the prototype chain
        use_counts[187] = 0;
        let proto = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(&raw const Namespace, c"import * as ns from 'export * from \"export default 1;\";';export const result = Object.create(ns).default;".as_ptr());
        rt::check!(
            Value::IsUndefined(Local_Value::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    proto,
                    c"result".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(proto, \"result\")->IsUndefined()"
        );
        let _cmp = CmpLEImpl_i32_i32(1, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"1 <= use_counts[kCounter]");
        *global_use_counts.p() = std::ptr::null_mut::<i32>();
    }
}

pub static ModuleTest_ExportStarMissingDefaultUseCounter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ExportStarMissingDefaultUseCounter_Test_test_info_() {
    *ModuleTest_ExportStarMissingDefaultUseCounter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a744_ba744);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExportStarMissingDefaultUseCounter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1802,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1802,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1802,
            ),
            __Cr_unique_ptr_a744_ba744::release({
                *t_4.p() = make_unique_c2a0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ExportStarMissingDefaultUseCounter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

impl ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810 {
    #[inline]
    pub unsafe fn call(this: *const Self, source_text: *const i8) -> Local_Object {
        let origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                (*this).this_ as *mut v8_TestWithIsolate,
                c"file.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate((*this).this_ as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            v8_TestWithIsolate::NewString((*this).this_ as *mut v8_TestWithIsolate, source_text),
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate((*this).this_ as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context((*this).this_ as *const TestWithContext),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const module),
            TestWithContext::context((*this).this_ as *const TestWithContext),
        ));
        MaybeLocal_Object::ToLocalChecked(&mut Value::ToObject(
            Local_Value::op_arrow(&Module::GetModuleNamespace(
                Local_Module::op_arrow(&raw const module),
                module_import_phase::kEvaluation,
            )),
            TestWithContext::context((*this).this_ as *const TestWithContext),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810 {
    pub this_: *mut ModuleTest_ExportStarMissingDefaultUseCounter_Test,
}

impl ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822 {
    #[inline]
    pub unsafe fn call(this: *const Self, ns: Local_Object, name: *const i8) -> Local_Value {
        MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const ns),
            TestWithContext::context((*this).this_ as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString((*this).this_ as *mut v8_TestWithIsolate, name)),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822 {
    pub this_: *mut ModuleTest_ExportStarMissingDefaultUseCounter_Test,
}

impl ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1865 {
    #[inline]
    pub unsafe fn __invoke(context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        Self::call(std::ptr::null::<Self>(), context, module)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize) -> MaybeLocal_Promise {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize) -> MaybeLocal_Promise> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        let resolver = MaybeLocal_Resolver::ToLocalChecked(&mut Promise_Resolver::New(context));
        Maybe_bool::ToChecked(&Promise_Resolver::Resolve(
            Local_Resolver::op_arrow(&raw const resolver),
            context,
            Local_Value::new_Primitive(Undefined(Isolate::GetCurrent())),
        ));
        MaybeLocal_Promise::new_Promise(Promise_Resolver::GetPromise(Local_Resolver::op_arrow(&raw const resolver)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1865 {
    pub _empty: u8,
}

pub static deferred_throwing_dependency: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_deferred_throwing_dependency() { rt::at_exit(deferred_throwing_dependency.p()); }

pub unsafe fn ResolveDeferredThrowingDependency(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
        deferred_throwing_dependency.p() as *const PersistentBase_Module,
        Isolate::GetCurrent(),
    ))
}

pub unsafe fn ResolveDeferredThrowingDependency_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Module {
    ResolveDeferredThrowingDependency(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub static deferred_rejections_reported: rt::Global<i32> = rt::Global::new(0);

// Models what an embedder does from its rejection hook: build an Error, which
// enters a no-exception API scope and captures a stack trace over the frames
// that are still live -- here, including the API callback below.
pub unsafe fn RecordRejectionAndBuildError(message: PromiseRejectMessage) {
    if PromiseRejectMessage::GetEvent(&raw const message) as i32 != kPromiseRejectWithNoHandler as i32 {
        return;
    }
    *deferred_rejections_reported.p() = (*deferred_rejections_reported.p()).wrapping_add(1);
    let isolate = Isolate::GetCurrent();
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    Exception::Error(
        String_::NewFromUtf8Literal_9(isolate, c"rejected".as_ptr() as *const [i8; 9], new_string_type::kNormal),
        Local_Value::new(),
    );
}

// An API callback that stringifies its argument. Calling it leaves an
// API callback exit frame on the stack for the stack walk above to summarize.
pub unsafe fn StringifyCallback(info: *const FunctionCallbackInfo_Value) {
    let mut unused = Local_String_::new();
    // Deliberately ignore failure: the point is that ToString evaluates the
    // deferred module, which throws.
    MaybeLocal_String_::ToLocal_String_(
        &Value::ToString(
            Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
            Isolate::GetCurrentContext(Isolate::GetCurrent()),
        ),
        &raw mut unused,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_DeferredModuleRejectionInsideApiCallback_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_DeferredModuleRejectionInsideApiCallback_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_DeferredModuleRejectionInsideApiCallback_Test),
    pub delete: unsafe fn(*mut ModuleTest_DeferredModuleRejectionInsideApiCallback_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_DeferredModuleRejectionInsideApiCallback_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_DeferredModuleRejectionInsideApiCallback_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_DeferredModuleRejectionInsideApiCallback_Test),
    pub Setup: unsafe fn(
        *mut ModuleTest_DeferredModuleRejectionInsideApiCallback_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_DeferredModuleRejectionInsideApiCallback_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_DeferredModuleRejectionInsideApiCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_DeferredModuleRejectionInsideApiCallback_Test_vtable {
        destroy: ModuleTest_DeferredModuleRejectionInsideApiCallback_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_DeferredModuleRejectionInsideApiCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_DeferredModuleRejectionInsideApiCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_DeferredModuleRejectionInsideApiCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_DeferredModuleRejectionInsideApiCallback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut defer_imports = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut defer_imports, &raw mut (*v8_flags.p()).js_defer_import_eval, true);
        let _defer_imports = rt::guard(&raw mut defer_imports);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        *deferred_rejections_reported.p() = 0;
        Isolate::SetPromiseRejectCallback(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(RecordRejectionAndBuildError),
        );
        // Install the API callback as a global function.
        let tmpl = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(StringifyCallback),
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
        rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(this as *const TestWithContext)))), TestWithContext::context(this as *const TestWithContext), Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"stringify".as_ptr())), Local_Value::new_Function(MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(Local_FunctionTemplate::op_arrow(&raw const tmpl), TestWithContext::context(this as *const TestWithContext)))))), V8_Fatal, c"context() ->Global() ->Set(context(), NewString(\"stringify\"), tmpl->GetFunction(context()).ToLocalChecked()) .FromJust()");
        // The dependency throws a primitive, so the rejection value is not already a
        // native Error and the host hook has to fabricate one.
        let dependency_origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"dependency.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut dependency_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"throw 123;".as_ptr()),
            &raw const dependency_origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _dependency_source = rt::guard(&raw mut dependency_source);
        let dependency = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut dependency_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        PersistentBase_Module::Reset_Module(
            deferred_throwing_dependency.p() as *mut PersistentBase_Module,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw const dependency,
        );
        let origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"test.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"import defer * as ns from 'dependency.js';\nglobalThis.threw = false;\ntry { stringify(ns); } catch (e) { globalThis.threw = e; }\n".as_ptr()), &raw const origin, std::ptr::null_mut::<ScriptCompiler_CachedData>(), std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>());
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveDeferredThrowingDependency_plain),
                None
            )),
            V8_Fatal,
            c"module->InstantiateModule(context(), ResolveDeferredThrowingDependency) .FromJust()"
        );
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch = rt::guard(&raw mut try_catch);
            rt::check!(
                !Module::Evaluate(
                    Local_Module::op_arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!module->Evaluate(context()).IsEmpty()"
            );
            rt::check!(!TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        }
        let _cmp = CmpEQImpl_i32_i32(1, *deferred_rejections_reported.p());
        rt::check!(_cmp, V8_Fatal, c"1 == deferred_rejections_reported");
        let _cmp =
            CmpEQImpl_Status_Status(Module::kErrored, Module::GetStatus(Local_Module::op_arrow(&raw const dependency)));
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == dependency->GetStatus()");
        // ...and the exception surfaced to JS through the API callback unchanged.
        let threw = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"threw".as_ptr())),
        ));
        rt::check!(Value::IsNumber(Local_Value::op_arrow(&raw const threw)), V8_Fatal, c"threw->IsNumber()");
        let _cmp = CmpEQImpl_i32_f64(123, Number::Value(Local_Number::op_arrow(&threw.As_Number())));
        rt::check!(_cmp, V8_Fatal, c"123 == threw.As<v8::Number>()->Value()");
        PersistentBase_Module::Reset(deferred_throwing_dependency.p() as *mut PersistentBase_Module);
        Isolate::SetPromiseRejectCallback(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), None);
    }
}

pub static ModuleTest_DeferredModuleRejectionInsideApiCallback_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ModuleTest_DeferredModuleRejectionInsideApiCallback_Test_test_info_() {
    *ModuleTest_DeferredModuleRejectionInsideApiCallback_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_653c);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeferredModuleRejectionInsideApiCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1974,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1974,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1974,
            ),
            unique_ptr_653c::release({
                *t_4.p() = make_unique_91cb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_DeferredModuleRejectionInsideApiCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static errored_synthetic_dependency: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_errored_synthetic_dependency() { rt::at_exit(errored_synthetic_dependency.p()); }

pub unsafe fn ResolveErroredSyntheticDependency(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
        errored_synthetic_dependency.p() as *const PersistentBase_Module,
        Isolate::GetCurrent(),
    ))
}

pub unsafe fn ResolveErroredSyntheticDependency_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Module {
    ResolveErroredSyntheticDependency(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub static synthetic_unhandled_rejections: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn CountSyntheticUnhandledRejections(message: PromiseRejectMessage) {
    if PromiseRejectMessage::GetEvent(&raw const message) as i32 == kPromiseRejectWithNoHandler as i32 {
        *synthetic_unhandled_rejections.p() = (*synthetic_unhandled_rejections.p()).wrapping_add(1);
    } else if PromiseRejectMessage::GetEvent(&raw const message) as i32 == kPromiseHandlerAddedAfterReject as i32 {
        *synthetic_unhandled_rejections.p() = (*synthetic_unhandled_rejections.p()).wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ErroredSyntheticModuleDependency_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ErroredSyntheticModuleDependency_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleTest_ErroredSyntheticModuleDependency_Test),
    pub delete: unsafe fn(*mut ModuleTest_ErroredSyntheticModuleDependency_Test),
    pub SetUp: unsafe fn(*mut ModuleTest_ErroredSyntheticModuleDependency_Test),
    pub TearDown: unsafe fn(*mut ModuleTest_ErroredSyntheticModuleDependency_Test),
    pub TestBody: unsafe fn(*mut ModuleTest_ErroredSyntheticModuleDependency_Test),
    pub Setup:
        unsafe fn(*mut ModuleTest_ErroredSyntheticModuleDependency_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleTest_ErroredSyntheticModuleDependency_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleTest_ErroredSyntheticModuleDependency_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTest_ErroredSyntheticModuleDependency_Test_vtable {
        destroy: ModuleTest_ErroredSyntheticModuleDependency_Test::dtor,
        delete: |p0| unsafe {
            ModuleTest_ErroredSyntheticModuleDependency_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleTest_ErroredSyntheticModuleDependency_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleTest_ErroredSyntheticModuleDependency_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ErroredSyntheticModuleDependency_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut defer_imports = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut defer_imports, &raw mut (*v8_flags.p()).js_defer_import_eval, true);
        let _defer_imports = rt::guard(&raw mut defer_imports);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        *synthetic_unhandled_rejections.p() = 0;
        Isolate::SetPromiseRejectCallback(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(CountSyntheticUnhandledRejections),
        );
        let mut export_name = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"x".as_ptr());
        let synthetic = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"errored_synthetic".as_ptr()),
            &span_const_Local_String_::new_Local_String__ptr(&raw mut export_name, 1),
            ModuleTest_ErroredSyntheticModuleDependency_Test_TestBody_Lambda::to_fn(
                &ModuleTest_ErroredSyntheticModuleDependency_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local_Data::new(),
        );
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local_Module::op_arrow(&raw const synthetic),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"synthetic ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch = rt::guard(&raw mut try_catch);
            rt::check!(
                Module::Evaluate(
                    Local_Module::op_arrow(&raw const synthetic),
                    TestWithContext::context(this as *const TestWithContext)
                )
                .IsEmpty(),
                V8_Fatal,
                c"synthetic->Evaluate(context()).IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        let _cmp =
            CmpEQImpl_Status_Status(Module::kErrored, Module::GetStatus(Local_Module::op_arrow(&raw const synthetic)));
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == synthetic->GetStatus()");
        let _cmp = CmpEQImpl_i32_i32(0, *synthetic_unhandled_rejections.p());
        rt::check!(_cmp, V8_Fatal, c"0 == synthetic_unhandled_rejections");
        PersistentBase_Module::Reset_Module(
            errored_synthetic_dependency.p() as *mut PersistentBase_Module,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw const synthetic,
        );
        let origin = ModuleOrigin(
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"importer.js".as_ptr(),
            )),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"import 'errored_synthetic';\n".as_ptr()),
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let importer = MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local_Module::op_arrow(&raw const importer),
                TestWithContext::context(this as *const TestWithContext),
                Some(ResolveErroredSyntheticDependency_plain),
                None
            )),
            V8_Fatal,
            c"importer->InstantiateModule(context(), ResolveErroredSyntheticDependency) .FromJust()"
        );
        let eval_result = Local_Value::new_Promise(MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const importer),
            TestWithContext::context(this as *const TestWithContext),
        )));
        let promise: Local_Promise = eval_result.As_Promise();
        let _cmp =
            CmpEQImpl_Status_Status(Module::kErrored, Module::GetStatus(Local_Module::op_arrow(&raw const importer)));
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == importer->GetStatus()");
        let _cmp = CmpEQImpl_PromiseState_PromiseState(
            Promise::kRejected,
            Promise::State(Local_Promise::op_arrow(&raw const promise)),
        );
        rt::check!(_cmp, V8_Fatal, c"Promise::kRejected == promise->State()");
        let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
            &Module::GetException(Local_Module::op_arrow(&raw const synthetic)),
            &Module::GetException(Local_Module::op_arrow(&raw const importer)),
        );
        rt::check!(_cmp, V8_Fatal, c"synthetic->GetException() == importer->GetException()");
        let _cmp = CmpEQImpl_i32_i32(1, *synthetic_unhandled_rejections.p());
        rt::check!(_cmp, V8_Fatal, c"1 == synthetic_unhandled_rejections");
        // Re-evaluating the errored synthetic module returns the cached capability
        // without materializing a second rejected promise.
        let synthetic_promise: Local_Promise = MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(
            Local_Module::op_arrow(&raw const synthetic),
            TestWithContext::context(this as *const TestWithContext),
        ))
        .As_Promise();
        let _cmp = CmpEQImpl_PromiseState_PromiseState(
            Promise::kRejected,
            Promise::State(Local_Promise::op_arrow(&raw const synthetic_promise)),
        );
        rt::check!(_cmp, V8_Fatal, c"Promise::kRejected == synthetic_promise->State()");
        let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
            &Module::GetException(Local_Module::op_arrow(&raw const synthetic)),
            &Promise::Result_(Local_Promise::op_arrow(&raw const synthetic_promise)),
        );
        rt::check!(_cmp, V8_Fatal, c"synthetic->GetException() == synthetic_promise->Result()");
        let _cmp = CmpEQImpl_i32_i32(1, *synthetic_unhandled_rejections.p());
        rt::check!(_cmp, V8_Fatal, c"1 == synthetic_unhandled_rejections");
        PersistentBase_Module::Reset(errored_synthetic_dependency.p() as *mut PersistentBase_Module);
        Isolate::SetPromiseRejectCallback(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), None);
    }
}

pub static ModuleTest_ErroredSyntheticModuleDependency_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ErroredSyntheticModuleDependency_Test_test_info_() {
    *ModuleTest_ErroredSyntheticModuleDependency_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_45a0);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ErroredSyntheticModuleDependency".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2048,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                2048,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                2048,
            ),
            unique_ptr_45a0::release({
                *t_4.p() = make_unique_0384();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ErroredSyntheticModuleDependency_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

impl ModuleTest_ErroredSyntheticModuleDependency_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        Self::call(std::ptr::null::<Self>(), context, module)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize) -> MaybeLocal_Promise {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize) -> MaybeLocal_Promise> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, context: Local_Context, module: Local_Module) -> MaybeLocal_Promise {
        let isolate = Isolate::GetCurrent();
        // Re-entrantly evaluating a kEvaluating synthetic module via its
        // deferred namespace must fail ReadyForSyncExecution with a TypeError.
        {
            let mut reentrant_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut reentrant_catch, isolate);
            let _reentrant_catch = rt::guard(&raw mut reentrant_catch);
            let deferred_ns: Local_Object =
                Module::GetModuleNamespace(Local_Module::op_arrow(&raw const module), module_import_phase::kDefer)
                    .As_Object();
            rt::check!(
                Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const deferred_ns),
                    context,
                    Local_Value::new_String_(String_::NewFromUtf8Literal_2(
                        isolate,
                        c"x".as_ptr() as *const [i8; 2],
                        new_string_type::kNormal
                    ))
                )
                .IsEmpty(),
                V8_Fatal,
                c"deferred_ns ->Get(context, String::NewFromUtf8Literal(isolate, \"x\")) .IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(&raw const reentrant_catch), V8_Fatal, c"reentrant_catch.HasCaught()");
        }
        Isolate::ThrowException(
            isolate,
            Exception::Error(
                String_::NewFromUtf8Literal_21(
                    isolate,
                    c"synthetic eval error".as_ptr() as *const [i8; 21],
                    new_string_type::kNormal,
                ),
                Local_Value::new(),
            ),
        );
        MaybeLocal_Promise::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ErroredSyntheticModuleDependency_Test_TestBody_Lambda {
    pub _empty: u8,
}
