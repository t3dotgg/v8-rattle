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
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask::microtasks_policy;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{
    Boolean, Int32, Null, Number, Primitive, String_, String__Utf8Value, True, Undefined, new_string_type,
};
use crate::include::v8_promise::{
    Promise, PromiseRejectMessage, Promise_Resolver, kPromiseHandlerAddedAfterReject, kPromiseRejectWithNoHandler,
};
use crate::include::v8_script::{
    Location, Module, ModuleRequest, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask,
    ScriptCompiler_Source,
};
use crate::include::v8_template::{FunctionTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4cff_d4cff, __Cr_unique_ptr_759c_6759c, __Cr_unique_ptr_a744_ba744, make_unique_T_712,
    unique_ptr_007f, unique_ptr_03e6, unique_ptr_1316, unique_ptr_20e7, unique_ptr_2c7d, unique_ptr_3126,
    unique_ptr_3d37, unique_ptr_4143, unique_ptr_45a0, unique_ptr_46e5, unique_ptr_4ac8, unique_ptr_4c95,
    unique_ptr_5548, unique_ptr_5a44, unique_ptr_653c, unique_ptr_776f, unique_ptr_7fc9, unique_ptr_8cca,
    unique_ptr_8dca, unique_ptr_DynamicImportData, unique_ptr_a0bb, unique_ptr_aebb, unique_ptr_b184, unique_ptr_b753,
    unique_ptr_c9d9, unique_ptr_cc99, unique_ptr_def0, unique_ptr_e663, unique_ptr_f90a, unique_ptr_fda5,
};
use crate::lib::__vector::vector::vector_Global_Module;
use crate::lib::span::{__Cr_span_af3c9, span_const_Local_String_};
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string,
};
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_8b9dd, base_CmpEQImpl_T_T_424_a50cb,
    base_CmpEQImpl_T_T_424_b8453,
};
use crate::src::copies::base::logging::CmpEQImpl_i32_f64;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_Local_Value_ref_Local_Value_ref;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::libc__::src::src::string::to_string_usize;

pub unsafe fn ModuleOrigin(resource_name: Local<Value>, isolate: *mut Isolate) -> ScriptOrigin {
    rt::local!(origin, ScriptOrigin);
    ScriptOrigin::ctor(
        origin,
        resource_name,
        0,
        0,
        false,
        -1,
        Local::<Value>::new(),
        false,
        false,
        true,
        Local::<Data>::new(),
    );
    *origin
}

pub static dep1_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_dep1_global() {
    rt::at_exit!(dep1_global.p());
}

pub static dep2_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_dep2_global() {
    rt::at_exit!(dep2_global.p());
}

pub unsafe fn ResolveCallback(
    context: Local<Context>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const import_attributes)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    let isolate = Isolate::GetCurrent();
    if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const specifier) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./dep1.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            dep1_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const specifier) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./dep2.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            dep2_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else {
        Isolate::ThrowException(
            isolate,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"boom".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
        );
        MaybeLocal::<Module>::new()
    }
}

pub unsafe fn ResolveCallback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
    ResolveCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationFailures1_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationFailures1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let mut module: Local<Module>;
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './foo.js';\nexport {} from './bar.js';".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"file.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local::<Module>::op_arrow(&raw const module));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                2,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const module_requests)),
            );
            rt::check!(_cmp, V8_Fatal, c"2 == module_requests->Length()");
            rt::check!(
                Data::IsModuleRequest(Local::<Data>::op_arrow(&FixedArray::Get(
                    Local::<FixedArray>::op_arrow(&raw const module_requests),
                    0
                ))),
                V8_Fatal,
                c"module_requests->Get(0)->IsModuleRequest()"
            );
            let module_request_0 = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const module_requests), 0)
                .v8_As_const_432_fa655::<ModuleRequest>();
            rt::check!(
                Value::StrictEquals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"./foo.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::new_T_373::<String_>(ModuleRequest::GetSpecifier(
                        Local::<ModuleRequest>::op_arrow(&raw const module_request_0)
                    ))
                ),
                V8_Fatal,
                c"NewString(\"./foo.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let mut offset =
                ModuleRequest::GetSourceOffset(Local::<ModuleRequest>::op_arrow(&raw const module_request_0));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(7, offset);
            rt::check!(_cmp, V8_Fatal, c"7 == offset");
            let mut loc = Module::SourceOffsetToLocation(Local::<Module>::op_arrow(&raw const module), offset);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"0 == loc.GetLineNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(7, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"7 == loc.GetColumnNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&ModuleRequest::GetImportAttributes(Local::<
                    ModuleRequest,
                >::op_arrow(
                    &raw const module_request_0,
                )))),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == module_request_0->GetImportAttributes()->Length()");
            rt::check!(
                Data::IsModuleRequest(Local::<Data>::op_arrow(&FixedArray::Get(
                    Local::<FixedArray>::op_arrow(&raw const module_requests),
                    1
                ))),
                V8_Fatal,
                c"module_requests->Get(1)->IsModuleRequest()"
            );
            let module_request_1 = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const module_requests), 1)
                .v8_As_const_432_fa655::<ModuleRequest>();
            rt::check!(
                Value::StrictEquals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"./bar.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::new_T_373::<String_>(ModuleRequest::GetSpecifier(
                        Local::<ModuleRequest>::op_arrow(&raw const module_request_1)
                    ))
                ),
                V8_Fatal,
                c"NewString(\"./bar.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
            offset = ModuleRequest::GetSourceOffset(Local::<ModuleRequest>::op_arrow(&raw const module_request_1));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(34, offset);
            rt::check!(_cmp, V8_Fatal, c"34 == offset");
            loc = Module::SourceOffsetToLocation(Local::<Module>::op_arrow(&raw const module), offset);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"1 == loc.GetLineNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(15, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"15 == loc.GetColumnNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&ModuleRequest::GetImportAttributes(Local::<
                    ModuleRequest,
                >::op_arrow(
                    &raw const module_request_1,
                )))),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == module_request_1->GetImportAttributes()->Length()");
        }
        // Instantiation should fail.
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch = rt::guard(inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(ResolveCallback_plain),
                    None
                )
                .v8_IsNothing_const_179c1(),
                V8_Fatal,
                c"module->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&TryCatch::Exception(inner_try_catch)),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        // Start over again...
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './dep1.js';\nexport {} from './bar.js';".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"file.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
        }
        // dep1.js
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                rt::EMPTY.as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"dep1.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            let dep1 = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                dep1_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const dep1,
            );
        }
        // Instantiation should fail because a sub-module fails to resolve.
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch_2 = rt::guard(inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(ResolveCallback_plain),
                    None
                )
                .v8_IsNothing_const_179c1(),
                V8_Fatal,
                c"module->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&TryCatch::Exception(inner_try_catch)),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        PersistentBase::<Module>::Reset(dep1_global.p() as *mut PersistentBase<Module>);
    }
}

pub static ModuleTest_ModuleInstantiationFailures1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationFailures1_Test_test_info_() {
    *ModuleTest_ModuleInstantiationFailures1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5548);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                65,
            ),
            unique_ptr_5548::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleInstantiationFailures1_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleInstantiationFailures1_Test>::internal_new_8fb71(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationFailures1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static fooModule_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_fooModule_global() {
    rt::at_exit!(fooModule_global.p());
}

pub static barModule_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_barModule_global() {
    rt::at_exit!(barModule_global.p());
}

pub unsafe fn ResolveCallbackWithImportAttributes(
    context: Local<Context>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let isolate = Isolate::GetCurrent();
    if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const specifier) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./foo.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const import_attributes)),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            fooModule_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const specifier) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./bar.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const import_attributes)),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == import_attributes->Length()");
        let attribute_key = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const import_attributes), 0)
            .v8_As_const_432_fa655::<Value>()
            .v8_As_const_432_fa655::<String_>();
        rt::check!(
            Value::StrictEquals(
                Local::<String_>::op_arrow(&MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    c"a".as_ptr(),
                    new_string_type::kNormal,
                    -1
                ))) as *const Value,
                Local::<Value>::new_T_373::<String_>(attribute_key)
            ),
            V8_Fatal,
            c"String::NewFromUtf8(isolate, \"a\") .ToLocalChecked() ->StrictEquals(attribute_key)"
        );
        let attribute_value = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const import_attributes), 1)
            .v8_As_const_432_fa655::<Value>()
            .v8_As_const_432_fa655::<String_>();
        rt::check!(
            Value::StrictEquals(
                Local::<String_>::op_arrow(&MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    c"b".as_ptr(),
                    new_string_type::kNormal,
                    -1
                ))) as *const Value,
                Local::<Value>::new_T_373::<String_>(attribute_value)
            ),
            V8_Fatal,
            c"String::NewFromUtf8(isolate, \"b\") .ToLocalChecked() ->StrictEquals(attribute_value)"
        );
        let attribute_source_offset_object =
            FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const import_attributes), 2);
        let attribute_source_offset_int32 = MaybeLocal::<Int32>::ToLocalChecked(&mut Value::ToInt32(
            Local::<Value>::op_arrow(&attribute_source_offset_object.v8_As_const_432_fa655::<Value>()),
            context,
        ));
        let attribute_source_offset = Int32::Value(Local::<Int32>::op_arrow(&raw const attribute_source_offset_int32));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(61, attribute_source_offset);
        rt::check!(_cmp, V8_Fatal, c"61 == attribute_source_offset");
        let mut loc =
            Module::SourceOffsetToLocation(Local::<Module>::op_arrow(&raw const referrer), attribute_source_offset);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Location::GetLineNumber(&raw mut loc));
        rt::check!(_cmp, V8_Fatal, c"1 == loc.GetLineNumber()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(33, Location::GetColumnNumber(&raw mut loc));
        rt::check!(_cmp, V8_Fatal, c"33 == loc.GetColumnNumber()");
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            barModule_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else {
        Isolate::ThrowException(
            isolate,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"boom".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
        );
        MaybeLocal::<Module>::new()
    }
}

pub unsafe fn ResolveCallbackWithImportAttributes_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
    ResolveCallbackWithImportAttributes(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationWithImportAttributes_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationWithImportAttributes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let prev_import_attributes = (*v8_flags.p()).harmony_import_attributes.to_bool();
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).harmony_import_attributes, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let module: Local<Module>;
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './foo.js' with { };\nexport {} from './bar.js' with { a: 'b' };".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"file.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local::<Module>::op_arrow(&raw const module));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                2,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const module_requests)),
            );
            rt::check!(_cmp, V8_Fatal, c"2 == module_requests->Length()");
            let module_request_0 = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const module_requests), 0)
                .v8_As_const_432_fa655::<ModuleRequest>();
            rt::check!(
                Value::StrictEquals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"./foo.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::new_T_373::<String_>(ModuleRequest::GetSpecifier(
                        Local::<ModuleRequest>::op_arrow(&raw const module_request_0)
                    ))
                ),
                V8_Fatal,
                c"NewString(\"./foo.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let mut offset =
                ModuleRequest::GetSourceOffset(Local::<ModuleRequest>::op_arrow(&raw const module_request_0));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(7, offset);
            rt::check!(_cmp, V8_Fatal, c"7 == offset");
            let mut loc = Module::SourceOffsetToLocation(Local::<Module>::op_arrow(&raw const module), offset);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"0 == loc.GetLineNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(7, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"7 == loc.GetColumnNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&ModuleRequest::GetImportAttributes(Local::<
                    ModuleRequest,
                >::op_arrow(
                    &raw const module_request_0,
                )))),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == module_request_0->GetImportAttributes()->Length()");
            let module_request_1 = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const module_requests), 1)
                .v8_As_const_432_fa655::<ModuleRequest>();
            rt::check!(
                Value::StrictEquals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"./bar.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::new_T_373::<String_>(ModuleRequest::GetSpecifier(
                        Local::<ModuleRequest>::op_arrow(&raw const module_request_1)
                    ))
                ),
                V8_Fatal,
                c"NewString(\"./bar.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
            offset = ModuleRequest::GetSourceOffset(Local::<ModuleRequest>::op_arrow(&raw const module_request_1));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(43, offset);
            rt::check!(_cmp, V8_Fatal, c"43 == offset");
            loc = Module::SourceOffsetToLocation(Local::<Module>::op_arrow(&raw const module), offset);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"1 == loc.GetLineNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(15, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"15 == loc.GetColumnNumber()");
            let import_attributes_1 =
                ModuleRequest::GetImportAttributes(Local::<ModuleRequest>::op_arrow(&raw const module_request_1));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                3,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const import_attributes_1)),
            );
            rt::check!(_cmp, V8_Fatal, c"3 == import_attributes_1->Length()");
            let attribute_key = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const import_attributes_1), 0)
                .v8_As_const_432_fa655::<String_>();
            rt::check!(
                Value::StrictEquals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"a".as_ptr()
                    )) as *const Value,
                    Local::<Value>::new_T_373::<String_>(attribute_key)
                ),
                V8_Fatal,
                c"NewString(\"a\")->StrictEquals(attribute_key)"
            );
            let attribute_value = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const import_attributes_1), 1)
                .v8_As_const_432_fa655::<String_>();
            rt::check!(
                Value::StrictEquals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"b".as_ptr()
                    )) as *const Value,
                    Local::<Value>::new_T_373::<String_>(attribute_value)
                ),
                V8_Fatal,
                c"NewString(\"b\")->StrictEquals(attribute_value)"
            );
            let attribute_source_offset = Int32::Value(Local::<Int32>::op_arrow(
                &FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const import_attributes_1), 2)
                    .v8_As_const_432_fa655::<Int32>(),
            ));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(61, attribute_source_offset);
            rt::check!(_cmp, V8_Fatal, c"61 == attribute_source_offset");
            loc = Module::SourceOffsetToLocation(Local::<Module>::op_arrow(&raw const module), attribute_source_offset);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Location::GetLineNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"1 == loc.GetLineNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(33, Location::GetColumnNumber(&raw mut loc));
            rt::check!(_cmp, V8_Fatal, c"33 == loc.GetColumnNumber()");
        }
        // foo.js
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"Object.expando = 40".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"foo.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            let fooModule = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                fooModule_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const fooModule,
            );
        }
        // bar.js
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"Object.expando += 2".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"bar.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            let barModule = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                barModule_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const barModule,
            );
        }
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveCallbackWithImportAttributes_plain),
                None
            )),
            V8_Fatal,
            c"module->InstantiateModule(context(), ResolveCallbackWithImportAttributes) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        let mut result = MaybeLocal::<Value>::new_T_747::<Promise>(Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kEvaluated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise =
            Local::<Promise>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(&raw mut result));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
            Promise::kFulfilled,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(&Promise::Result_(Local::<Promise>::op_arrow(
                &raw const promise
            )))),
            V8_Fatal,
            c"promise->Result()->IsUndefined()"
        );
        // TODO(v8:12781): One IsInt32 matcher be added in
        // gmock-support.h, we could use IsInt32 to replace
        // this.
        let res = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"Object.expando".as_ptr(),
        );
        rt::check!(Value::IsInt32(Local::<Value>::op_arrow(&raw const res)), V8_Fatal, c"res->IsInt32()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            42,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const res),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"42 == res->Int32Value(context()).FromJust()");
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).harmony_import_attributes, prev_import_attributes);
        PersistentBase::<Module>::Reset(fooModule_global.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::Reset(barModule_global.p() as *mut PersistentBase<Module>);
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_2c7d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleInstantiationWithImportAttributes_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleInstantiationWithImportAttributes_Test>::internal_new_cbec2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationWithImportAttributes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationFailures2_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationFailures2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        // root1.js
        let root: Local<Module> = {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './dep1.js'; import './dep2.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"root1.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ))
        };
        // dep1.js
        let dep1: Local<Module>;
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"export let x = 42".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"dep1.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            dep1 = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                dep1_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const dep1,
            );
        }
        // dep2.js
        let mut dep2: Local<Module>;
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import {foo} from './dep3.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"dep2.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            dep2 = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                dep2_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const dep2,
            );
        }
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch = rt::guard(inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const root),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(ResolveCallback_plain),
                    None
                )
                .v8_IsNothing_const_179c1(),
                V8_Fatal,
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&TryCatch::Exception(inner_try_catch)),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const root)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == root->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const dep1)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dep1->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const dep2)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dep2->GetStatus()");
        }
        // Change dep2.js
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import {foo} from './dep2.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"dep2.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_4 = rt::guard(&raw mut source);
            dep2 = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                dep2_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const dep2,
            );
        }
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch_2 = rt::guard(inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const root),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(ResolveCallback_plain),
                    None
                )
                .v8_IsNothing_const_179c1(),
                V8_Fatal,
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                !Value::StrictEquals(
                    Local::<Value>::op_arrow(&TryCatch::Exception(inner_try_catch)),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"!inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const root)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == root->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kInstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const dep1)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == dep1->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const dep2)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dep2->GetStatus()");
        }
        // Change dep2.js again
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import {foo} from './dep3.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"dep2.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_5 = rt::guard(&raw mut source);
            dep2 = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                dep2_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const dep2,
            );
        }
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch_3 = rt::guard(inner_try_catch);
            rt::check!(
                Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const root),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(ResolveCallback_plain),
                    None
                )
                .v8_IsNothing_const_179c1(),
                V8_Fatal,
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            rt::check!(TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&TryCatch::Exception(inner_try_catch)),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const root)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == root->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kInstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const dep1)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == dep1->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const dep2)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dep2->GetStatus()");
        }
        PersistentBase::<Module>::Reset(dep1_global.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::Reset(dep2_global.p() as *mut PersistentBase<Module>);
    }
}

pub static ModuleTest_ModuleInstantiationFailures2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationFailures2_Test_test_info_() {
    *ModuleTest_ModuleInstantiationFailures2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46e5);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                290,
            ),
            unique_ptr_46e5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleInstantiationFailures2_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleInstantiationFailures2_Test>::internal_new_2ddf4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationFailures2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn CompileSpecifierAsModuleResolveCallback(
    context: Local<Context>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const import_attributes)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    let isolate = Isolate::GetCurrent();
    let origin = ModuleOrigin(
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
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
    MaybeLocal::<Module>::v8_new_T_741_65e77(MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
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
) -> MaybeLocal<Module> {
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
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"import 'Object.expando = 5';import 'Object.expando *= 2';".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"file.js".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        let mut result = MaybeLocal::<Value>::new_T_747::<Promise>(Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kEvaluated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise = MaybeLocal::<Value>::ToLocalChecked(&raw mut result).v8_As_const_432_fa655::<Promise>();
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
            Promise::kFulfilled,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(&Promise::Result_(Local::<Promise>::op_arrow(
                &raw const promise
            )))),
            V8_Fatal,
            c"promise->Result()->IsUndefined()"
        );
        // TODO(v8:12781): One IsInt32 matcher be added in
        // gmock-support.h, we could use IsInt32 to replace
        // this.
        let res = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"Object.expando".as_ptr(),
        );
        rt::check!(Value::IsInt32(Local::<Value>::op_arrow(&raw const res)), V8_Fatal, c"res->IsInt32()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            10,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const res),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"10 == res->Int32Value(context()).FromJust()");
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleEvaluation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluation_Test_test_info_() {
    *ModuleTest_ModuleEvaluation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3126);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    387,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                387,
            ),
            unique_ptr_3126::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleEvaluation_Test>>(TestFactoryImpl::<
                    ModuleTest_ModuleEvaluation_Test,
                >::internal_new_54b10(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationError1_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationError1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"Object.x = (Object.x || 0) + 1; throw 'boom';".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"file.js".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch = rt::guard(inner_try_catch);
            let mut result = MaybeLocal::<Value>::new_T_747::<Promise>(Module::Evaluate(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kErrored,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
            let exception = Module::GetException(Local::<Module>::op_arrow(&raw const module));
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&raw const exception),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(v8:12781): One IsInt32 matcher be added in
            // gmock-support.h, we could use IsInt32 to replace
            // this.
            let res = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"Object.x".as_ptr(),
            );
            rt::check!(Value::IsInt32(Local::<Value>::op_arrow(&raw const res)), V8_Fatal, c"res->IsInt32()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                1,
                Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                    Local::<Value>::op_arrow(&raw const res),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"1 == res->Int32Value(context()).FromJust()");
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            rt::check!(!TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"!inner_try_catch.HasCaught()");
            let promise = MaybeLocal::<Value>::ToLocalChecked(&raw mut result).v8_As_const_432_fa655::<Promise>();
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &Promise::Result_(Local::<Promise>::op_arrow(&raw const promise)),
                &Module::GetException(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"promise->Result() == module->GetException()");
        }
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch_2 = rt::guard(inner_try_catch);
            let mut result = MaybeLocal::<Value>::new_T_747::<Promise>(Module::Evaluate(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kErrored,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
            let exception = Module::GetException(Local::<Module>::op_arrow(&raw const module));
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&raw const exception),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(v8:12781): One IsInt32 matcher be added in
            // gmock-support.h, we could use IsInt32 to replace
            // this.
            let res = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"Object.x".as_ptr(),
            );
            rt::check!(Value::IsInt32(Local::<Value>::op_arrow(&raw const res)), V8_Fatal, c"res->IsInt32()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                1,
                Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                    Local::<Value>::op_arrow(&raw const res),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"1 == res->Int32Value(context()).FromJust()");
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            rt::check!(!TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"!inner_try_catch.HasCaught()");
            let promise = MaybeLocal::<Value>::ToLocalChecked(&raw mut result).v8_As_const_432_fa655::<Promise>();
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &Promise::Result_(Local::<Promise>::op_arrow(&raw const promise)),
                &Module::GetException(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"promise->Result() == module->GetException()");
        }
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleEvaluationError1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationError1_Test_test_info_() {
    *ModuleTest_ModuleEvaluationError1_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_007f);
            string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        423,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    423,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    423,
                ),
                unique_ptr_007f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleEvaluationError1_Test>>(
                        TestFactoryImpl::<ModuleTest_ModuleEvaluationError1_Test>::internal_new_d6051(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ModuleTest_ModuleEvaluationError1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static failure_module_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_failure_module_global() {
    rt::at_exit!(failure_module_global.p());
}

pub static dependent_module_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_dependent_module_global() {
    rt::at_exit!(dependent_module_global.p());
}

pub unsafe fn ResolveCallbackForModuleEvaluationError2(
    context: Local<Context>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const import_attributes)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    let isolate = Isolate::GetCurrent();
    if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const specifier) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./failure.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            failure_module_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else {
        rt::check!(
            Value::StrictEquals(
                Local::<String_>::op_arrow(&raw const specifier) as *const Value,
                Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    c"./dependent.js".as_ptr(),
                    new_string_type::kNormal,
                    -1
                )))
            ),
            V8_Fatal,
            c"specifier->StrictEquals( String::NewFromUtf8(isolate, \"./dependent.js\").ToLocalChecked())"
        );
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            dependent_module_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    }
}

pub unsafe fn ResolveCallbackForModuleEvaluationError2_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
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
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationError2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let failure_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"throw 'boom';".as_ptr(),
        );
        let failure_origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"failure.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut failure_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            failure_text,
            &raw const failure_origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _failure_source = rt::guard(&raw mut failure_source);
        let failure_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut failure_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
            failure_module_global.p() as *mut PersistentBase<Module>,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw const failure_module,
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const failure_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == failure_module->GetStatus()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const failure_module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveCallbackForModuleEvaluationError2_plain),
                None
            )),
            V8_Fatal,
            c"failure_module ->InstantiateModule(context(), ResolveCallbackForModuleEvaluationError2) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const failure_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == failure_module->GetStatus()");
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch = rt::guard(inner_try_catch);
            let mut result = MaybeLocal::<Value>::new_T_747::<Promise>(Module::Evaluate(
                Local::<Module>::op_arrow(&raw const failure_module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kErrored,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == failure_module->GetStatus()");
            let exception = Module::GetException(Local::<Module>::op_arrow(&raw const failure_module));
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&raw const exception),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            rt::check!(!TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"!inner_try_catch.HasCaught()");
            let promise = MaybeLocal::<Value>::ToLocalChecked(&raw mut result).v8_As_const_432_fa655::<Promise>();
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &Promise::Result_(Local::<Promise>::op_arrow(&raw const promise)),
                &Module::GetException(Local::<Module>::op_arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"promise->Result() == failure_module->GetException()");
        }
        let dependent_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"import './failure.js'; export const c = 123;".as_ptr(),
        );
        let dependent_origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"dependent.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut dependent_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            dependent_text,
            &raw const dependent_origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _dependent_source = rt::guard(&raw mut dependent_source);
        let dependent_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut dependent_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
            dependent_module_global.p() as *mut PersistentBase<Module>,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw const dependent_module,
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const dependent_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == dependent_module->GetStatus()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const dependent_module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveCallbackForModuleEvaluationError2_plain),
                None
            )),
            V8_Fatal,
            c"dependent_module ->InstantiateModule(context(), ResolveCallbackForModuleEvaluationError2) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const dependent_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == dependent_module->GetStatus()");
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch_2 = rt::guard(inner_try_catch);
            let mut result = MaybeLocal::<Value>::new_T_747::<Promise>(Module::Evaluate(
                Local::<Module>::op_arrow(&raw const dependent_module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kErrored,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const dependent_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == dependent_module->GetStatus()");
            let exception = Module::GetException(Local::<Module>::op_arrow(&raw const dependent_module));
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&raw const exception),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &raw const exception,
                &Module::GetException(Local::<Module>::op_arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"exception == failure_module->GetException()");
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            rt::check!(!TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"!inner_try_catch.HasCaught()");
            let promise = MaybeLocal::<Value>::ToLocalChecked(&raw mut result).v8_As_const_432_fa655::<Promise>();
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &Promise::Result_(Local::<Promise>::op_arrow(&raw const promise)),
                &Module::GetException(Local::<Module>::op_arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, V8_Fatal, c"promise->Result() == failure_module->GetException()");
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&Module::GetException(Local::<Module>::op_arrow(
                        &raw const failure_module
                    ))),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"failure_module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
        }
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        PersistentBase::<Module>::Reset(failure_module_global.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::Reset(dependent_module_global.p() as *mut PersistentBase<Module>);
    }
}

pub static ModuleTest_ModuleEvaluationError2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationError2_Test_test_info_() {
    *ModuleTest_ModuleEvaluationError2_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a0bb);
            string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        507,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    507,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    507,
                ),
                unique_ptr_a0bb::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleEvaluationError2_Test>>(
                        TestFactoryImpl::<ModuleTest_ModuleEvaluationError2_Test>::internal_new_d1c26(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ModuleTest_ModuleEvaluationError2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationCompletion1_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationCompletion1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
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
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                src,
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"file.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kInstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            // Evaluate twice.
            let result_1 =
                Local::<Value>::new_T_373::<Promise>(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kEvaluated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let result_2 =
                Local::<Value>::new_T_373::<Promise>(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kEvaluated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let promise = result_1.v8_As_const_432_fa655::<Promise>();
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local::<Value>::op_arrow(&Promise::Result_(Local::<Promise>::op_arrow(
                    &raw const promise
                )))),
                V8_Fatal,
                c"promise->Result()->IsUndefined()"
            );
            // Second evaluation should return the same promise.
            let promise_too = result_2.v8_As_const_432_fa655::<Promise>();
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Promise, Promise>(&raw const promise, &raw const promise_too);
            rt::check!(_cmp, V8_Fatal, c"promise == promise_too");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise_too)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise_too->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local::<Value>::op_arrow(&Promise::Result_(Local::<Promise>::op_arrow(
                    &raw const promise_too
                )))),
                V8_Fatal,
                c"promise_too->Result()->IsUndefined()"
            );
        }
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleEvaluationCompletion1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationCompletion1_Test_test_info_() {
    *ModuleTest_ModuleEvaluationCompletion1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a44);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    580,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                580,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                580,
            ),
            unique_ptr_5a44::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleEvaluationCompletion1_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleEvaluationCompletion1_Test>::internal_new_37717(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationCompletion1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationCompletion2_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationCompletion2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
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
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                src,
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"file.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kInstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let result_1 =
                Local::<Value>::new_T_373::<Promise>(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kEvaluated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let result_2 =
                Local::<Value>::new_T_373::<Promise>(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kEvaluated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let promise = result_1.v8_As_const_432_fa655::<Promise>();
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local::<Value>::op_arrow(&Promise::Result_(Local::<Promise>::op_arrow(
                    &raw const promise
                )))),
                V8_Fatal,
                c"promise->Result()->IsUndefined()"
            );
            // Second Evaluation should return the same promise.
            let promise_too = result_2.v8_As_const_432_fa655::<Promise>();
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Promise, Promise>(&raw const promise, &raw const promise_too);
            rt::check!(_cmp, V8_Fatal, c"promise == promise_too");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise_too)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise_too->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local::<Value>::op_arrow(&Promise::Result_(Local::<Promise>::op_arrow(
                    &raw const promise_too
                )))),
                V8_Fatal,
                c"promise_too->Result()->IsUndefined()"
            );
        }
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleEvaluationCompletion2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleEvaluationCompletion2_Test_test_info_() {
    *ModuleTest_ModuleEvaluationCompletion2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4143);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    636,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                636,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                636,
            ),
            unique_ptr_4143::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleEvaluationCompletion2_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleEvaluationCompletion2_Test>::internal_new_7412a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationCompletion2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleNamespace_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleNamespace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let ReferenceError = MaybeLocal::<Object>::ToLocalChecked(&mut Value::ToObject(
            Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"ReferenceError".as_ptr(),
            )),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"import {a, b} from 'export var a = 1; export let b = 2';export function geta() {return a};export function getb() {return b};export let radio = 3;export var gaga = 4;".as_ptr());
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"file.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        let ns =
            Module::GetModuleNamespace(Local::<Module>::op_arrow(&raw const module), module_import_phase::kEvaluation);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        let nsobj = MaybeLocal::<Object>::ToLocalChecked(&mut Value::ToObject(
            Local::<Value>::op_arrow(&raw const ns),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_8b9dd::<Context, Context>(
            &MaybeLocal::<Context>::ToLocalChecked(&mut Object::GetCreationContext_Isolate_ptr(
                Local::<Object>::op_arrow(&raw const nsobj),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            &WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        );
        rt::check!(_cmp, V8_Fatal, c"nsobj->GetCreationContext(isolate()).ToLocalChecked() == context()");
        // a, b
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const nsobj),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"a".as_ptr()
                        )
                    )
                )
            ))),
            V8_Fatal,
            c"nsobj->Get(context(), NewString(\"a\")).ToLocalChecked()->IsUndefined()"
        );
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const nsobj),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"b".as_ptr()
                        )
                    )
                )
            ))),
            V8_Fatal,
            c"nsobj->Get(context(), NewString(\"b\")).ToLocalChecked()->IsUndefined()"
        );
        // geta
        let geta = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const nsobj),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"geta".as_ptr(),
                ),
            ),
        ));
        let a = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&geta.v8_As_const_432_fa655::<Function>()),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            geta,
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        rt::check!(Value::IsUndefined(Local::<Value>::op_arrow(&raw const a)), V8_Fatal, c"a->IsUndefined()");
        // getb
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch = rt::guard(inner_try_catch);
            let getb = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const nsobj),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"getb".as_ptr(),
                    ),
                ),
            ));
            rt::check!(
                Function::Call(
                    Local::<Function>::op_arrow(&getb.v8_As_const_432_fa655::<Function>()),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    getb,
                    0,
                    std::ptr::null_mut::<Local<Value>>()
                )
                .IsEmpty(),
                V8_Fatal,
                c"getb.As<v8::Function>()->Call(context(), getb, 0, nullptr).IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Value::InstanceOf(
                    Local::<Value>::op_arrow(&TryCatch::Exception(inner_try_catch)),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    ReferenceError
                )),
                V8_Fatal,
                c"inner_try_catch.Exception() ->InstanceOf(context(), ReferenceError) .FromJust()"
            );
        }
        // radio
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch_2 = rt::guard(inner_try_catch);
            rt::check!(
                Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const nsobj),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"radio".as_ptr()
                        )
                    )
                )
                .IsEmpty(),
                V8_Fatal,
                c"nsobj->Get(context(), NewString(\"radio\")).IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Value::InstanceOf(
                    Local::<Value>::op_arrow(&TryCatch::Exception(inner_try_catch)),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    ReferenceError
                )),
                V8_Fatal,
                c"inner_try_catch.Exception() ->InstanceOf(context(), ReferenceError) .FromJust()"
            );
        }
        // gaga
        let gaga = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const nsobj),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"gaga".as_ptr(),
                ),
            ),
        ));
        rt::check!(Value::IsUndefined(Local::<Value>::op_arrow(&raw const gaga)), V8_Fatal, c"gaga->IsUndefined()");
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kEvaluated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        // geta
        let geta = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const nsobj),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"geta".as_ptr(),
                ),
            ),
        ));
        let a = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&geta.v8_As_const_432_fa655::<Function>()),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            geta,
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const a),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == a->Int32Value(context()).FromJust()");
        // getb
        let getb = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const nsobj),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"getb".as_ptr(),
                ),
            ),
        ));
        let b = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&getb.v8_As_const_432_fa655::<Function>()),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            getb,
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const b),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == b->Int32Value(context()).FromJust()");
        // radio
        let radio = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const nsobj),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"radio".as_ptr(),
                ),
            ),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const radio),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == radio->Int32Value(context()).FromJust()");
        // gaga
        let gaga = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const nsobj),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"gaga".as_ptr(),
                ),
            ),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const gaga),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == gaga->Int32Value(context()).FromJust()");
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleNamespace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleNamespace_Test_test_info_() {
    *ModuleTest_ModuleNamespace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b184);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    690,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                690,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                690,
            ),
            unique_ptr_b184::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleNamespace_Test>>(TestFactoryImpl::<
                    ModuleTest_ModuleNamespace_Test,
                >::internal_new_baa1b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleNamespace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwait_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationTopLevelAwait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let sources: [*const i8; 3] =
            [c"await 42".as_ptr(), c"import 'await 42';".as_ptr(), c"import '42'; import 'await 42';".as_ptr()];
        for src in rt::values_in(&raw const sources) {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                src,
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"file.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kInstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise =
                Local::<Promise>::v8_Cast_T_416_3c565(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kEvaluated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kFulfilled,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
            rt::check!(
                Value::IsUndefined(Local::<Value>::op_arrow(&Promise::Result_(Local::<Promise>::op_arrow(
                    &raw const promise
                )))),
                V8_Fatal,
                c"promise->Result()->IsUndefined()"
            );
            rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    795,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                795,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                795,
            ),
            unique_ptr_4c95::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleEvaluationTopLevelAwait_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleEvaluationTopLevelAwait_Test>::internal_new_a6cc3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationTopLevelAwait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwaitError_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationTopLevelAwaitError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let sources: [*const i8; 3] = [
            c"await 42; throw 'boom';".as_ptr(),
            c"import 'await 42; throw \"boom\";';".as_ptr(),
            c"import '42'; import 'await 42; throw \"boom\";';".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                src,
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"file.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kInstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise =
                Local::<Promise>::v8_Cast_T_416_3c565(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kErrored,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&Promise::Result_(Local::<Promise>::op_arrow(&raw const promise))),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"promise->Result()->StrictEquals(NewString(\"boom\"))"
            );
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&Module::GetException(Local::<Module>::op_arrow(&raw const module))),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(cbruni) I am not sure, but this might not be supposed to throw
            // because it is async.
            rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    825,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                825,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                825,
            ),
            unique_ptr_20e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleEvaluationTopLevelAwaitError_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleEvaluationTopLevelAwaitError_Test>::internal_new_24272(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationTopLevelAwaitError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicImportData {
    pub isolate: *mut Isolate,
    pub resolver: Global<Promise_Resolver>,
    pub context: Global<Context>,
    pub should_resolve: bool,
}

impl DynamicImportData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global::<Context>::dtor(&raw mut (*this).context);
        Global::<Promise_Resolver>::dtor(&raw mut (*this).resolver);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate_: *mut Isolate,
        resolver_: Local<Promise_Resolver>,
        context_: Local<Context>,
        should_resolve_: bool,
    ) {
        (*this).isolate = isolate_;
        (*this).resolver = Global::<Promise_Resolver>::new();
        (*this).context = Global::<Context>::new();
        (*this).should_resolve = should_resolve_;
        PersistentBase::<Promise_Resolver>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).resolver.base,
            (*this).isolate,
            &raw const resolver_,
        );
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context.base,
            (*this).isolate,
            &raw const context_,
        );
    }
}

pub unsafe fn DoHostImportModuleDynamically(data: Local<Data>) {
    let mut import_data_ = unique_ptr_DynamicImportData::new_165(External::Value(
        Local::<External>::op_arrow(&data.v8_As_const_432_fa655::<External>()),
        kExternalPointerTypeTagDefault,
    ) as *mut DynamicImportData);
    let _import_data_ = rt::guard(&raw mut import_data_);
    let isolate = (*import_data_.op_arrow()).isolate;
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let resolver =
        PersistentBase::<Promise_Resolver>::Get(&raw const (*import_data_.op_arrow()).resolver.base, isolate);
    let realm = PersistentBase::<Context>::Get(&raw const (*import_data_.op_arrow()).context.base, isolate);
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, realm);
    let _context_scope = rt::guard(context_scope);
    if (*import_data_.op_arrow()).should_resolve {
        Maybe::<bool>::v8_ToChecked_const_dd023(&Promise_Resolver::Resolve(
            Local::<Promise_Resolver>::op_arrow(&raw const resolver),
            realm,
            Local::<Value>::new_T_373::<Boolean>(True(isolate)),
        ));
    } else {
        Maybe::<bool>::v8_ToChecked_const_dd023(&Promise_Resolver::Reject(
            Local::<Promise_Resolver>::op_arrow(&raw const resolver),
            realm,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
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
    context: Local<Context>,
    host_defined_options: Local<Data>,
    resource_name: Local<Value>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
) -> MaybeLocal<Promise> {
    let isolate = Isolate::GetCurrent();
    let resolver = MaybeLocal::<Promise_Resolver>::ToLocalChecked(&mut Promise_Resolver::New(context));
    let data = rt::operator_new(size_of::<DynamicImportData>()) as *mut DynamicImportData;
    DynamicImportData::ctor(data, isolate, resolver, context, true);
    let this_2 = Context::GetMicrotaskQueue(Local::<Context>::op_arrow(&raw const context));
    MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
        this_2 as *mut MicrotaskQueue,
        isolate,
        Some(DoHostImportModuleDynamically_plain),
        Local::<Data>::new_T_373::<External>(External::New(
            isolate,
            data as *mut rt::c_void,
            kExternalPointerTypeTagDefault,
        )),
    );
    MaybeLocal::<Promise>::v8_new_T_741_65e77(Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(
        &raw const resolver,
    )))
}

pub unsafe fn HostImportModuleDynamicallyCallbackResolve_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> MaybeLocal<Promise> {
    HostImportModuleDynamicallyCallbackResolve(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn HostImportModuleDynamicallyCallbackReject(
    context: Local<Context>,
    host_defined_options: Local<Data>,
    resource_name: Local<Value>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
) -> MaybeLocal<Promise> {
    let isolate = Isolate::GetCurrent();
    let resolver = MaybeLocal::<Promise_Resolver>::ToLocalChecked(&mut Promise_Resolver::New(context));
    let data = rt::operator_new(size_of::<DynamicImportData>()) as *mut DynamicImportData;
    DynamicImportData::ctor(data, isolate, resolver, context, false);
    let this_2 = Context::GetMicrotaskQueue(Local::<Context>::op_arrow(&raw const context));
    MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
        this_2 as *mut MicrotaskQueue,
        isolate,
        Some(DoHostImportModuleDynamically_plain),
        Local::<Data>::new_T_373::<External>(External::New(
            isolate,
            data as *mut rt::c_void,
            kExternalPointerTypeTagDefault,
        )),
    );
    MaybeLocal::<Promise>::v8_new_T_741_65e77(Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(
        &raw const resolver,
    )))
}

pub unsafe fn HostImportModuleDynamicallyCallbackReject_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> MaybeLocal<Promise> {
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
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        Isolate::SetMicrotasksPolicy(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            microtasks_policy::kExplicit,
        );
        Isolate::SetHostImportModuleDynamicallyCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(HostImportModuleDynamicallyCallbackResolve_plain),
        );
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let sources: [*const i8; 3] = [
            c"await import('foo');".as_ptr(),
            c"import 'await import(\"foo\");';".as_ptr(),
            c"import '42'; import 'await import(\"foo\");';".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                src,
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"file.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kInstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise =
                Local::<Promise>::v8_Cast_T_416_3c565(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kEvaluated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kPending,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kPending");
            rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
            Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    926,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                926,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                926,
            ),
            unique_ptr_e663::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test>,
                >(TestFactoryImpl::<
                    ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test,
                >::internal_new_b43c4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImport_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        Isolate::SetMicrotasksPolicy(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            microtasks_policy::kExplicit,
        );
        Isolate::SetHostImportModuleDynamicallyCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(HostImportModuleDynamicallyCallbackReject_plain),
        );
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let sources: [*const i8; 3] = [
            c"await import('foo');".as_ptr(),
            c"import 'await import(\"foo\");';".as_ptr(),
            c"import '42'; import 'await import(\"foo\");';".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                src,
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"file.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(CompileSpecifierAsModuleResolveCallback_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kInstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise =
                Local::<Promise>::v8_Cast_T_416_3c565(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kEvaluated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kPending,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kPending");
            rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
            Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kErrored,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
                Promise::kRejected,
            );
            rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kRejected");
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&Promise::Result_(Local::<Promise>::op_arrow(&raw const promise))),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"promise->Result()->StrictEquals(NewString(\"boom\"))"
            );
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&Module::GetException(Local::<Module>::op_arrow(&raw const module))),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"boom".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
            rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    962,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                962,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                962,
            ),
            unique_ptr_f90a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test>,
                >(TestFactoryImpl::<
                    ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test,
                >::internal_new_b0e65());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleEvaluationTopLevelAwaitDynamicImportError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_TerminateExecutionTopLevelAwaitSync_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"terminate".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_TestBody_Lambda::to_fn(
                    &ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_TestBody_Lambda { _empty: 0 },
                ),
                Local::<Data>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            ))),
        ));
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"terminate(); while (true) {}".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"file.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        rt::check!(
            Module::Evaluate(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )
            )
            .IsEmpty(),
            V8_Fatal,
            c"module->Evaluate(context()).IsEmpty()"
        );
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            Module::kErrored,
        );
        rt::check!(_cmp, V8_Fatal, c"module->GetStatus() == Module::kErrored");
        let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Primitive>(
            &Module::GetException(Local::<Module>::op_arrow(&raw const module)),
            &Null(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1002,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1002,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1002,
            ),
            unique_ptr_8cca::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_TerminateExecutionTopLevelAwaitSync_Test>>(
                    TestFactoryImpl::<ModuleTest_TerminateExecutionTopLevelAwaitSync_Test>::internal_new_b4702(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_TerminateExecutionTopLevelAwaitSync_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

impl ModuleTest_TerminateExecutionTopLevelAwaitSync_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        Isolate::TerminateExecution(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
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
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"terminate".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_TestBody_Lambda::to_fn(
                    &ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_TestBody_Lambda { _empty: 0 },
                ),
                Local::<Data>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            ))),
        ));
        let eval_promise =
            MaybeLocal::<Promise_Resolver>::ToLocalChecked(&mut Promise_Resolver::New(WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )));
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"evalPromise".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Promise_Resolver>(eval_promise),
        ));
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"await evalPromise; terminate(); while (true) {}".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"file.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let promise =
            Local::<Promise>::v8_Cast_T_416_3c565(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            Module::kEvaluated,
        );
        rt::check!(_cmp, V8_Fatal, c"module->GetStatus() == Module::kEvaluated");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
            Promise::kPending,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == Promise::PromiseState::kPending");
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        rt::check!(!TryCatch::HasTerminated(try_catch), V8_Fatal, c"!try_catch.HasTerminated()");
        Maybe::<bool>::v8_ToChecked_const_dd023(&Promise_Resolver::Resolve(
            Local::<Promise_Resolver>::op_arrow(&raw const eval_promise),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<Primitive>(Undefined(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
        ));
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
            Promise::kPending,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == Promise::PromiseState::kPending");
        // The termination exception doesn't trigger the module's
        // catch handler, so the module isn't transitioned to kErrored.
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            Module::kEvaluated,
        );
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1033,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1033,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1033,
            ),
            unique_ptr_776f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test>>(
                    TestFactoryImpl::<ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test>::internal_new_83dd9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

impl ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        Isolate::TerminateExecution(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_TerminateExecutionTopLevelAwaitAsync_Test_TestBody_Lambda {
    pub _empty: u8,
}

pub static async_leaf_module_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_async_leaf_module_global() {
    rt::at_exit!(async_leaf_module_global.p());
}

pub static sync_leaf_module_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_sync_leaf_module_global() {
    rt::at_exit!(sync_leaf_module_global.p());
}

pub static cycle_self_module_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_cycle_self_module_global() {
    rt::at_exit!(cycle_self_module_global.p());
}

pub static cycle_one_module_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_cycle_one_module_global() {
    rt::at_exit!(cycle_one_module_global.p());
}

pub static cycle_two_module_global: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_cycle_two_module_global() {
    rt::at_exit!(cycle_two_module_global.p());
}

pub unsafe fn ResolveCallbackForIsGraphAsyncTopLevelAwait(
    context: Local<Context>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const import_attributes)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    let isolate = Isolate::GetCurrent();
    if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const specifier) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./async_leaf.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            async_leaf_module_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const specifier) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./sync_leaf.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            sync_leaf_module_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const specifier) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./cycle_self.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            cycle_self_module_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::StrictEquals(
        Local::<String_>::op_arrow(&raw const specifier) as *const Value,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"./cycle_one.js".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            cycle_one_module_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else {
        rt::check!(
            Value::StrictEquals(
                Local::<String_>::op_arrow(&raw const specifier) as *const Value,
                Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    c"./cycle_two.js".as_ptr(),
                    new_string_type::kNormal,
                    -1
                )))
            ),
            V8_Fatal,
            c"specifier->StrictEquals( String::NewFromUtf8(isolate, \"./cycle_two.js\").ToLocalChecked())"
        );
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            cycle_two_module_global.p() as *const PersistentBase<Module>,
            isolate,
        ))
    }
}

pub unsafe fn ResolveCallbackForIsGraphAsyncTopLevelAwait_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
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
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_IsGraphAsyncTopLevelAwait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"await notExecuted();".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"async_leaf.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let async_leaf_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                async_leaf_module_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const async_leaf_module,
            );
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local::<Module>::op_arrow(&raw const async_leaf_module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain), None)), V8_Fatal, c"async_leaf_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            rt::check!(
                Module::IsGraphAsync(Local::<Module>::op_arrow(&raw const async_leaf_module)),
                V8_Fatal,
                c"async_leaf_module->IsGraphAsync()"
            );
        }
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"notExecuted();".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"sync_leaf.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            let sync_leaf_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                sync_leaf_module_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const sync_leaf_module,
            );
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local::<Module>::op_arrow(&raw const sync_leaf_module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain), None)), V8_Fatal, c"sync_leaf_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            rt::check!(
                !Module::IsGraphAsync(Local::<Module>::op_arrow(&raw const sync_leaf_module)),
                V8_Fatal,
                c"!sync_leaf_module->IsGraphAsync()"
            );
        }
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './async_leaf.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"import_async.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()"
            );
            rt::check!(
                Module::IsGraphAsync(Local::<Module>::op_arrow(&raw const module)),
                V8_Fatal,
                c"module->IsGraphAsync()"
            );
        }
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './sync_leaf.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"import_sync.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_4 = rt::guard(&raw mut source);
            let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain),
                    None
                )),
                V8_Fatal,
                c"module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()"
            );
            rt::check!(
                !Module::IsGraphAsync(Local::<Module>::op_arrow(&raw const module)),
                V8_Fatal,
                c"!module->IsGraphAsync()"
            );
        }
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './cycle_self.js'\nimport './async_leaf.js'".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"cycle_self.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_5 = rt::guard(&raw mut source);
            let cycle_self_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                cycle_self_module_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const cycle_self_module,
            );
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local::<Module>::op_arrow(&raw const cycle_self_module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain), None)), V8_Fatal, c"cycle_self_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            rt::check!(
                Module::IsGraphAsync(Local::<Module>::op_arrow(&raw const cycle_self_module)),
                V8_Fatal,
                c"cycle_self_module->IsGraphAsync()"
            );
        }
        {
            let source_text1 = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './cycle_two.js'".as_ptr(),
            );
            let origin1 = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"cycle_one.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source1 = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text1,
                &raw const origin1,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source1 = rt::guard(&raw mut source1);
            let cycle_one_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source1,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                cycle_one_module_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const cycle_one_module,
            );
            let source_text2 = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './cycle_one.js'\nimport './async_leaf.js'".as_ptr(),
            );
            let origin2 = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"cycle_two.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source2 = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text2,
                &raw const origin2,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source2 = rt::guard(&raw mut source2);
            let cycle_two_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source2,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
                cycle_two_module_global.p() as *mut PersistentBase<Module>,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const cycle_two_module,
            );
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local::<Module>::op_arrow(&raw const cycle_one_module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Some(ResolveCallbackForIsGraphAsyncTopLevelAwait_plain), None)), V8_Fatal, c"cycle_one_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            rt::check!(
                Module::IsGraphAsync(Local::<Module>::op_arrow(&raw const cycle_one_module)),
                V8_Fatal,
                c"cycle_one_module->IsGraphAsync()"
            );
            rt::check!(
                Module::IsGraphAsync(Local::<Module>::op_arrow(&raw const cycle_two_module)),
                V8_Fatal,
                c"cycle_two_module->IsGraphAsync()"
            );
        }
        PersistentBase::<Module>::Reset(async_leaf_module_global.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::Reset(sync_leaf_module_global.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::Reset(cycle_self_module_global.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::Reset(cycle_one_module_global.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::Reset(cycle_two_module_global.p() as *mut PersistentBase<Module>);
    }
}

pub static ModuleTest_IsGraphAsyncTopLevelAwait_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_IsGraphAsyncTopLevelAwait_Test_test_info_() {
    *ModuleTest_IsGraphAsyncTopLevelAwait_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_def0);
            string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1115,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    1115,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    1115,
                ),
                unique_ptr_def0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_IsGraphAsyncTopLevelAwait_Test>>(
                        TestFactoryImpl::<ModuleTest_IsGraphAsyncTopLevelAwait_Test>::internal_new_c89f7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ModuleTest_IsGraphAsyncTopLevelAwait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static resolve_source_return_object_invoked: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn ResolveSourceReturnObject(
    context: Local<Context>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    let isolate = Isolate::GetCurrent();
    rt::check!(!specifier.base.base.IsEmpty(), V8_Fatal, c"!specifier.IsEmpty()");
    rt::local!(specifier_utf8, String__Utf8Value);
    String__Utf8Value::ctor(specifier_utf8, isolate, Local::<Value>::new_T_373::<String_>(specifier));
    let _specifier_utf8 = rt::guard(specifier_utf8);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"my-mod".as_ptr(), String__Utf8Value::op_deref(specifier_utf8)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"my-mod\", *specifier_utf8)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const import_attributes)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == import_attributes->Length()");
    *resolve_source_return_object_invoked.p() = true;
    MaybeLocal::<Object>::v8_new_T_741_65e77(Object::New(isolate))
}

pub unsafe fn ResolveSourceReturnObject_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Object> {
    ResolveSourceReturnObject(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_IsGraphAsyncImportSource_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_IsGraphAsyncImportSource_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(f, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(f, &raw mut (*v8_flags.p()).js_source_phase_imports, true);
        let _f = rt::guard(f);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        // Check that v8::Module::IsGraphAsync() returns false for source
        // phase imports.

        let url = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"www.google.com".as_ptr(),
        );
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"import source modSource from 'my-mod';".as_ptr(),
        );
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(url),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            true,
            Local::<Data>::new(),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(!*resolve_source_return_object_invoked.p(), V8_Fatal, c"!resolve_source_return_object_invoked");
        // There is no evaluation phase import.
        rt::check!(Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local::<Module>::op_arrow(&raw const module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), ModuleTest_IsGraphAsyncImportSource_Test_TestBody_Lambda::to_fn(&ModuleTest_IsGraphAsyncImportSource_Test_TestBody_Lambda { _empty: 0 }), Some(ResolveSourceReturnObject_plain)).v8_IsJust_const_90e4f(), V8_Fatal, c"module ->InstantiateModule( context(), [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Module> { UNREACHABLE(); }, ResolveSourceReturnObject) .IsJust()");
        rt::check!(*resolve_source_return_object_invoked.p(), V8_Fatal, c"resolve_source_return_object_invoked");
        // IsGraphAsync should return false
        let _cmp = CmpEQImpl_bool_bool(Module::IsGraphAsync(Local::<Module>::op_arrow(&raw const module)), false);
        rt::check!(_cmp, V8_Fatal, c"module->IsGraphAsync() == false");
    }
}

pub static ModuleTest_IsGraphAsyncImportSource_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_IsGraphAsyncImportSource_Test_test_info_() {
    *ModuleTest_IsGraphAsyncImportSource_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8dca);
            string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1239,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    1239,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    1239,
                ),
                unique_ptr_8dca::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_IsGraphAsyncImportSource_Test>>(
                        TestFactoryImpl::<ModuleTest_IsGraphAsyncImportSource_Test>::internal_new_a299a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ModuleTest_IsGraphAsyncImportSource_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

impl ModuleTest_IsGraphAsyncImportSource_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        Self::call(std::ptr::null::<Self>(), context, specifier, import_attributes, referrer)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<Module>> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: Local<Context>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        // There is no evaluation phase import.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_IsGraphAsyncImportSource_Test_TestBody_Lambda {
    pub _empty: u8,
}

/// Regression test: ResetGraph must handle source phase imports that store a
/// JSReceiver (not a Module) in requested_modules. Previously a DCHECK assumed
/// entries were either Undefined or WasmModuleObject, which is too narrow.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ResetGraphWithSourcePhaseImport_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ResetGraphWithSourcePhaseImport_Test_VTABLE.0.0.slots as *const rt::Table;
        // Regression test: ResetGraph must handle source phase imports that store a
        // JSReceiver (not a Module) in requested_modules. Previously a DCHECK assumed
        // entries were either Undefined or WasmModuleObject, which is too narrow.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(f, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(f, &raw mut (*v8_flags.p()).js_source_phase_imports, true);
        let _f = rt::guard(f);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        // A module with both a source phase import and an evaluation phase import.
        // The evaluation phase import will fail to resolve, triggering ResetGraph
        // which must safely skip the source phase entry.
        let url = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"www.google.com".as_ptr(),
        );
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"import source modSource from 'source-mod';import val from 'eval-mod';".as_ptr(),
        );
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(url),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            true,
            Local::<Data>::new(),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        // InstantiateModule should fail because the evaluation callback fails.
        // The source callback succeeds and returns a plain Object (not a Module).
        // ResetGraph then walks requested_modules which contains that plain Object.
        // Fail to resolve the evaluation phase import.
        // Return a plain Object for the source phase import.
        rt::check!(Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(Local::<Module>::op_arrow(&raw const module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be::to_fn(&local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be { _empty: 0 }), local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0::to_fn(&local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 { _empty: 0 })).v8_IsNothing_const_179c1(), V8_Fatal, c"module ->InstantiateModule( context(), [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Module> { return {}; }, [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Object> { return Object::New(Isolate::GetCurrent()); }) .IsNothing()");
        // Module should be back to unlinked after the failed instantiation.
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1279,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1279,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1279,
            ),
            __Cr_unique_ptr_4cff_d4cff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ResetGraphWithSourcePhaseImport_Test>>(
                    TestFactoryImpl::<ModuleTest_ResetGraphWithSourcePhaseImport_Test>::internal_new_52bf1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ResetGraphWithSourcePhaseImport_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        Self::call(std::ptr::null::<Self>(), context, specifier, import_attributes, referrer)
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Object> {
        Self::call(std::ptr::null::<Self>(), context, specifier, import_attributes, referrer)
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be {
    pub unsafe fn __invoke_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 {
    pub unsafe fn __invoke_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Object> {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<Module>> {
        Some(Self::__invoke_plain)
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<Object>> {
        Some(Self::__invoke_plain)
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_3c7be {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: Local<Context>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        // Fail to resolve the evaluation phase import.
        MaybeLocal::<Module>::new()
    }
}

impl local_ModuleTest_ResetGraphWithSourcePhaseImport_Test_TestBody_Lambda_1302_f74b0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: Local<Context>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Object> {
        // Return a plain Object for the source phase import.
        MaybeLocal::<Object>::v8_new_T_741_65e77(Object::New(Isolate::GetCurrent()))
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
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_HasTopLevelAwait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"await notExecuted();".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"async_leaf.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let async_leaf_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                Module::HasTopLevelAwait(Local::<Module>::op_arrow(&raw const async_leaf_module)),
                V8_Fatal,
                c"async_leaf_module->HasTopLevelAwait()"
            );
        }
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"notExecuted();".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"sync_leaf.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            let sync_leaf_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                !Module::HasTopLevelAwait(Local::<Module>::op_arrow(&raw const sync_leaf_module)),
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1323,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1323,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1323,
            ),
            unique_ptr_1316::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_HasTopLevelAwait_Test>>(TestFactoryImpl::<
                    ModuleTest_HasTopLevelAwait_Test,
                >::internal_new_aba75(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_HasTopLevelAwait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This test relies on v8::Module::Evaluate _not_ performing a microtask
        // checkpoint.
        Isolate::SetMicrotasksPolicy(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            microtasks_policy::kExplicit,
        );
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"await 0;".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"async_leaf.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let async_leaf_module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const async_leaf_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == async_leaf_module->GetStatus()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const async_leaf_module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"async_leaf_module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const async_leaf_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == async_leaf_module->GetStatus()");
        let promise1 =
            Local::<Promise>::v8_Cast_T_416_3c565(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                Local::<Module>::op_arrow(&raw const async_leaf_module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kEvaluated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const async_leaf_module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == async_leaf_module->GetStatus()");
        let promise2 =
            Local::<Promise>::v8_Cast_T_416_3c565(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                Local::<Module>::op_arrow(&raw const async_leaf_module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )));
        let _cmp = base_CmpEQImpl_T_T_424_b8453::<Promise, Promise>(&raw const promise1, &raw const promise2);
        rt::check!(_cmp, V8_Fatal, c"promise1 == promise2");
        Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::kFulfilled,
            Promise::State(Local::<Promise>::op_arrow(&raw const promise1)),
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
        rt::temp!(t_4, __Cr_unique_ptr_759c_6759c);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1344,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1344,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1344,
            ),
            __Cr_unique_ptr_759c_6759c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test>>(
                    TestFactoryImpl::<ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test>::internal_new_103cd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_AsyncEvaluatingInEvaluateEntryPoint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Test data for index-based module resolution
pub static index_modules_global: rt::Global<vector_Global_Module> = rt::Global::zeroed();

pub unsafe fn start_index_modules_global() {
    rt::at_exit!(index_modules_global.p());
}

pub unsafe fn ResolveModuleByIndexCallback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let isolate = Isolate::GetCurrent();
    let _cmp = CmpLEImpl_usize_usize(module_request_index, vector_Global_Module::size(index_modules_global.p()));
    rt::check!(_cmp, V8_Fatal, c"module_request_index <= index_modules_global.size()");
    MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
        vector_Global_Module::op_index(index_modules_global.p(), module_request_index) as *const PersistentBase<Module>,
        isolate,
    ))
}

pub unsafe fn ResolveModuleByIndexCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Module> {
    ResolveModuleByIndexCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

pub unsafe fn ResolveSourceByIndexUnreachableCallback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ResolveSourceByIndexUnreachableCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Object> {
    ResolveSourceByIndexUnreachableCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndex_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationByIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let module: Local<Module>;
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import { x } from './dep1.js';\nexport { y } from './dep2.js';\nexport const z = x;\n".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"main.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local::<Module>::op_arrow(&raw const module));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                2,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const module_requests)),
            );
            rt::check!(_cmp, V8_Fatal, c"2 == module_requests->Length()");
            // Verify the requests are in expected order
            let module_request_0 = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const module_requests), 0)
                .v8_As_const_432_fa655::<ModuleRequest>();
            rt::check!(
                Value::StrictEquals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"./dep1.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::new_T_373::<String_>(ModuleRequest::GetSpecifier(
                        Local::<ModuleRequest>::op_arrow(&raw const module_request_0)
                    ))
                ),
                V8_Fatal,
                c"NewString(\"./dep1.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let module_request_1 = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const module_requests), 1)
                .v8_As_const_432_fa655::<ModuleRequest>();
            rt::check!(
                Value::StrictEquals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"./dep2.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::new_T_373::<String_>(ModuleRequest::GetSpecifier(
                        Local::<ModuleRequest>::op_arrow(&raw const module_request_1)
                    ))
                ),
                V8_Fatal,
                c"NewString(\"./dep2.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
        }
        // Create dependency modules to be resolved by index
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"export const x = 42;".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"dep1.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            let mut dep1 = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            vector_Global_Module::emplace_back_Isolate_ptr_ref_T_1091(
                index_modules_global.p(),
                &mut WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut dep1,
            );
        }
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"export const y = 24;".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"dep2.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_3 = rt::guard(&raw mut source);
            let mut dep2 = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            vector_Global_Module::emplace_back_Isolate_ptr_ref_T_1091(
                index_modules_global.p(),
                &mut WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut dep2,
            );
        }
        // Instantiate using index-based callback
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(Local::<Module>::op_arrow(&raw const module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Some(ResolveModuleByIndexCallback_plain), Some(ResolveSourceByIndexUnreachableCallback_plain))), V8_Fatal, c"module ->InstantiateModule(context(), ResolveModuleByIndexCallback, ResolveSourceByIndexUnreachableCallback) .FromJust()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        // Verify evaluation works
        let mut result = MaybeLocal::<Value>::new_T_747::<Promise>(Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kEvaluated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise =
            Local::<Promise>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(&raw mut result));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
            Promise::kFulfilled,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            42,
            Maybe::<i32>::v8_ToChecked_const_dd023(&Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                    &mut Object::Get_Local_Context_Local_Value(
                        Local::<Object>::op_arrow(
                            &Module::GetModuleNamespace(
                                Local::<Module>::op_arrow(&raw const module),
                                module_import_phase::kEvaluation,
                            )
                            .v8_As_const_432_fa655::<Object>(),
                        ),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"z".as_ptr(),
                            ),
                        ),
                    ),
                )),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"42 == module->GetModuleNamespace() .As<v8::Object>() ->Get(context(), NewString(\"z\")) .ToLocalChecked() ->Int32Value(context()) .ToChecked()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            24,
            Maybe::<i32>::v8_ToChecked_const_dd023(&Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                    &mut Object::Get_Local_Context_Local_Value(
                        Local::<Object>::op_arrow(
                            &Module::GetModuleNamespace(
                                Local::<Module>::op_arrow(&raw const module),
                                module_import_phase::kEvaluation,
                            )
                            .v8_As_const_432_fa655::<Object>(),
                        ),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"y".as_ptr(),
                            ),
                        ),
                    ),
                )),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"24 == module->GetModuleNamespace() .As<v8::Object>() ->Get(context(), NewString(\"y\")) .ToLocalChecked() ->Int32Value(context()) .ToChecked()");
        // Clean up
        for mod_ in rt::each(
            vector_Global_Module::begin(index_modules_global.p()).__i_,
            vector_Global_Module::end(index_modules_global.p()).__i_,
        ) {
            PersistentBase::<Module>::Reset(mod_ as *mut PersistentBase<Module>);
        }
        vector_Global_Module::__Cr_clear_327e9(index_modules_global.p());
    }
}

pub static ModuleTest_ModuleInstantiationByIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationByIndex_Test_test_info_() {
    *ModuleTest_ModuleInstantiationByIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc99);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1389,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1389,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1389,
            ),
            unique_ptr_cc99::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleInstantiationByIndex_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleInstantiationByIndex_Test>::internal_new_7e076(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationByIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static resolve_module_by_index_failure_called: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn ResolveModuleByIndexFailureCallback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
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
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            string::__Cr_c_str_const_e0295(&raw const message),
            new_string_type::kNormal,
            -1,
        ))),
    );
    MaybeLocal::<Module>::new()
}

pub unsafe fn ResolveModuleByIndexFailureCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Module> {
    ResolveModuleByIndexFailureCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndexFailure_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationByIndexFailure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let module: Local<Module>;
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import './dep1.js';\nimport './dep2.js';\nimport './dep3.js';".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"main.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local::<Module>::op_arrow(&raw const module));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                3,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const module_requests)),
            );
            rt::check!(_cmp, V8_Fatal, c"3 == module_requests->Length()");
        }
        // Instantiation should fail and the callback should only be called once.
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch = rt::guard(inner_try_catch);
            rt::check!(Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(Local::<Module>::op_arrow(&raw const module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Some(ResolveModuleByIndexFailureCallback_plain), Some(ResolveSourceByIndexUnreachableCallback_plain)).v8_IsNothing_const_179c1(), V8_Fatal, c"module ->InstantiateModule(context(), ResolveModuleByIndexFailureCallback, ResolveSourceByIndexUnreachableCallback) .IsNothing()");
            rt::check!(TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&TryCatch::Exception(inner_try_catch)),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"module 0 not found".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals( NewString(\"module 0 not found\"))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        // Should not leak to the outer try-catch.
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    }
}

pub static ModuleTest_ModuleInstantiationByIndexFailure_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ModuleInstantiationByIndexFailure_Test_test_info_() {
    *ModuleTest_ModuleInstantiationByIndexFailure_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fda5);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1486,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1486,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1486,
            ),
            unique_ptr_fda5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleInstantiationByIndexFailure_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleInstantiationByIndexFailure_Test>::internal_new_16c11(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationByIndexFailure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static resolve_source_by_index_failure_called: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn ResolveSourceByIndexFailureCallback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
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
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            string::__Cr_c_str_const_e0295(&raw const message),
            new_string_type::kNormal,
            -1,
        ))),
    );
    MaybeLocal::<Object>::new()
}

pub unsafe fn ResolveSourceByIndexFailureCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Object> {
    ResolveSourceByIndexFailureCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

pub unsafe fn ResolveModuleByIndexUnreachableCallback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ResolveModuleByIndexUnreachableCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Module> {
    ResolveModuleByIndexUnreachableCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let prev_import_attributes = (*v8_flags.p()).js_source_phase_imports.to_bool();
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).js_source_phase_imports, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let module: Local<Module>;
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import source mod from './foo.wasm;'\nexport { mod };\n".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"main.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local::<Module>::op_arrow(&raw const module));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                1,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const module_requests)),
            );
            rt::check!(_cmp, V8_Fatal, c"1 == module_requests->Length()");
        }
        // Instantiation should fail and the callback should only be called once.
        {
            rt::local!(inner_try_catch, TryCatch);
            TryCatch::ctor(
                inner_try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _inner_try_catch = rt::guard(inner_try_catch);
            rt::check!(Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(Local::<Module>::op_arrow(&raw const module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Some(ResolveModuleByIndexUnreachableCallback_plain), Some(ResolveSourceByIndexFailureCallback_plain)).v8_IsNothing_const_179c1(), V8_Fatal, c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback, ResolveSourceByIndexFailureCallback) .IsNothing()");
            rt::check!(TryCatch::HasCaught(inner_try_catch), V8_Fatal, c"inner_try_catch.HasCaught()");
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&TryCatch::Exception(inner_try_catch)),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            c"module source 0 not found".as_ptr()
                        )
                    )
                ),
                V8_Fatal,
                c"inner_try_catch.Exception()->StrictEquals( NewString(\"module source 0 not found\"))"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        // Should not leak to the outer try-catch.
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).js_source_phase_imports, prev_import_attributes);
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1543,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1543,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1543,
            ),
            unique_ptr_7fc9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test>,
                >(TestFactoryImpl::<
                    ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test,
                >::internal_new_c6d19());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationByIndexWithSourceFaliure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// The bytes of a minimal WebAssembly module.
pub static kMinimalWasmModuleBytes: rt::Const<[u8; 8]> = rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);

pub static resolve_source_by_index_called: rt::Global<bool> = rt::Global::new(false);

pub static wasm_module_global: rt::Global<Global<Object>> = rt::Global::zeroed();

pub unsafe fn start_wasm_module_global() {
    rt::at_exit!(wasm_module_global.p());
}

pub unsafe fn ResolveSourceByIndexCallback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    rt::check!(!*resolve_source_by_index_called.p(), V8_Fatal, c"!resolve_source_by_index_called");
    *resolve_source_by_index_called.p() = true;
    let isolate = Isolate::GetCurrent();
    MaybeLocal::<Object>::v8_new_T_741_65e77(PersistentBase::<Object>::Get(
        wasm_module_global.p() as *const PersistentBase<Object>,
        isolate,
    ))
}

pub unsafe fn ResolveSourceByIndexCallback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Object> {
    ResolveSourceByIndexCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ModuleInstantiationByIndexWithSource_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ModuleInstantiationByIndexWithSource_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let prev_import_attributes = (*v8_flags.p()).js_source_phase_imports.to_bool();
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).js_source_phase_imports, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let module: Local<Module>;
        {
            let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import source mod from './foo.wasm';\nexport { mod };\n".as_ptr(),
            );
            let origin = ModuleOrigin(
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"main.js".as_ptr(),
                    ),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Module::kUninstantiated,
                Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
            );
            rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::GetModuleRequests(Local::<Module>::op_arrow(&raw const module));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                1,
                FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const module_requests)),
            );
            rt::check!(_cmp, V8_Fatal, c"1 == module_requests->Length()");
            let module_request_0 = FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const module_requests), 0)
                .v8_As_const_432_fa655::<ModuleRequest>();
            rt::check!(
                Value::StrictEquals(
                    Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"./foo.wasm".as_ptr()
                    )) as *const Value,
                    Local::<Value>::new_T_373::<String_>(ModuleRequest::GetSpecifier(
                        Local::<ModuleRequest>::op_arrow(&raw const module_request_0)
                    ))
                ),
                V8_Fatal,
                c"NewString(\"./foo.wasm\") ->StrictEquals(module_request_0->GetSpecifier())"
            );
            let _cmp = base_CmpEQImpl_T_T_424_a50cb(
                module_import_phase::kSource,
                ModuleRequest::GetPhase(Local::<ModuleRequest>::op_arrow(&raw const module_request_0)),
            );
            rt::check!(_cmp, V8_Fatal, c"v8::ModuleImportPhase::kSource == module_request_0->GetPhase()");
        }
        let wasm_module = MaybeLocal::<WasmModuleObject>::ToLocalChecked(&mut WasmModuleObject::Compile(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<8>(kMinimalWasmModuleBytes.p()),
        ));
        PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_82bdb::<WasmModuleObject>(
            wasm_module_global.p() as *mut PersistentBase<Object>,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw const wasm_module,
        );
        // Instantiate using index-based callback
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(Local::<Module>::op_arrow(&raw const module), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Some(ResolveModuleByIndexUnreachableCallback_plain), Some(ResolveSourceByIndexCallback_plain))), V8_Fatal, c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback, ResolveSourceByIndexCallback) .FromJust()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        // Verify evaluation works
        let mut result = MaybeLocal::<Value>::new_T_747::<Promise>(Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kEvaluated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise =
            Local::<Promise>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(&raw mut result));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
            Promise::kFulfilled,
        );
        rt::check!(_cmp, V8_Fatal, c"promise->State() == v8::Promise::kFulfilled");
        rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        let mod_ = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(
                &Module::GetModuleNamespace(
                    Local::<Module>::op_arrow(&raw const module),
                    module_import_phase::kEvaluation,
                )
                .v8_As_const_432_fa655::<Object>(),
            ),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"mod".as_ptr(),
                ),
            ),
        ));
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&raw const mod_),
                Local::<Value>::new_T_373::<Object>(PersistentBase::<Object>::Get(
                    wasm_module_global.p() as *const PersistentBase<Object>,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                    )
                ))
            ),
            V8_Fatal,
            c"mod->StrictEquals(wasm_module_global.Get(isolate()))"
        );
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).js_source_phase_imports, prev_import_attributes);
        PersistentBase::<Object>::Reset(wasm_module_global.p() as *mut PersistentBase<Object>);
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1599,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1599,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1599,
            ),
            unique_ptr_c9d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ModuleInstantiationByIndexWithSource_Test>>(
                    TestFactoryImpl::<ModuleTest_ModuleInstantiationByIndexWithSource_Test>::internal_new_b6d9d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ModuleInstantiationByIndexWithSource_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SourceTextModuleGetResourceName_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SourceTextModuleGetResourceName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let resource_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"test-module.js".as_ptr(),
        );
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"export const x = 42;".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(resource_name),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        // GetResourceName should work in all module states
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kEvaluated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1659,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1659,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1659,
            ),
            unique_ptr_b753::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_SourceTextModuleGetResourceName_Test>>(
                    TestFactoryImpl::<ModuleTest_SourceTextModuleGetResourceName_Test>::internal_new_d4445(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SourceTextModuleGetResourceName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SourceTextModuleGetResourceNameNonString_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SourceTextModuleGetResourceNameNonString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let resource_name = Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"export const x = 42;".as_ptr(),
        );
        let origin = ModuleOrigin(
            resource_name,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        // GetResourceName should work in all module states
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                resource_name
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                resource_name
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kEvaluated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1685,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1685,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1685,
            ),
            unique_ptr_4ac8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_SourceTextModuleGetResourceNameNonString_Test>>(
                    TestFactoryImpl::<ModuleTest_SourceTextModuleGetResourceNameNonString_Test>::internal_new_fb89a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SourceTextModuleGetResourceNameNonString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SourceTextModuleGetResourceNameInError_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SourceTextModuleGetResourceNameInError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let resource_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"test-module.js".as_ptr(),
        );
        let source_text = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"throw new Error('module error');".as_ptr(),
        );
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(resource_name),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kErrored,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1711,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1711,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1711,
            ),
            unique_ptr_03e6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_SourceTextModuleGetResourceNameInError_Test>>(
                    TestFactoryImpl::<ModuleTest_SourceTextModuleGetResourceNameInError_Test>::internal_new_89217(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SourceTextModuleGetResourceNameInError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_SyntheticModuleGetResourceName_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SyntheticModuleGetResourceName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let resource_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"synthetic-module".as_ptr(),
        );
        let module = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            resource_name,
            &span_const_Local_String_::__Cr_new_3936d(),
            ModuleTest_SyntheticModuleGetResourceName_Test_TestBody_Lambda::to_fn(
                &ModuleTest_SyntheticModuleGetResourceName_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local::<Data>::new(),
        );
        // GetResourceName should work in all module states
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kEvaluated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kEvaluated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1736,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1736,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1736,
            ),
            unique_ptr_aebb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_SyntheticModuleGetResourceName_Test>>(
                    TestFactoryImpl::<ModuleTest_SyntheticModuleGetResourceName_Test>::internal_new_c3e1e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SyntheticModuleGetResourceName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

impl ModuleTest_SyntheticModuleGetResourceName_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        Self::call(std::ptr::null::<Self>(), context, module)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize) -> MaybeLocal<Promise>> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        // Do nothing.
        let resolver = MaybeLocal::<Promise_Resolver>::ToLocalChecked(&mut Promise_Resolver::New(context));
        Maybe::<bool>::v8_ToChecked_const_dd023(&Promise_Resolver::Resolve(
            Local::<Promise_Resolver>::op_arrow(&raw const resolver),
            context,
            Local::<Value>::new_T_373::<Primitive>(Undefined(Isolate::GetCurrent())),
        ));
        MaybeLocal::<Promise>::v8_new_T_741_65e77(Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(
            &raw const resolver,
        )))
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
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_SyntheticModuleGetResourceNameInError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let resource_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"synthetic-module".as_ptr(),
        );
        let module = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            resource_name,
            &span_const_Local_String_::__Cr_new_3936d(),
            ModuleTest_SyntheticModuleGetResourceNameInError_Test_TestBody_Lambda::to_fn(
                &ModuleTest_SyntheticModuleGetResourceNameInError_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local::<Data>::new(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kUninstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kUninstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kInstantiated,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kInstantiated == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
            ),
            V8_Fatal,
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        rt::check!(
            Module::Evaluate(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )
            )
            .IsEmpty(),
            V8_Fatal,
            c"module->Evaluate(context()).IsEmpty()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kErrored,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const module)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == module->GetStatus()");
        rt::check!(
            Value::StrictEquals(
                Local::<Value>::op_arrow(&Module::GetResourceName(Local::<Module>::op_arrow(&raw const module))),
                Local::<Value>::new_T_373::<String_>(resource_name)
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1766,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1766,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1766,
            ),
            unique_ptr_3d37::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_SyntheticModuleGetResourceNameInError_Test>>(
                    TestFactoryImpl::<ModuleTest_SyntheticModuleGetResourceNameInError_Test>::internal_new_09b16(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_SyntheticModuleGetResourceNameInError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

impl ModuleTest_SyntheticModuleGetResourceNameInError_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        Self::call(std::ptr::null::<Self>(), context, module)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize) -> MaybeLocal<Promise>> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        // Throw an error.
        let isolate = Isolate::GetCurrent();
        Isolate::ThrowException(
            isolate,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<23, 23>(
                isolate,
                c"synthetic module error".as_ptr() as *const [i8; 23],
                new_string_type::kNormal,
            )),
        );
        MaybeLocal::<Promise>::new()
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
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ExportStarMissingDefaultUseCounter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
            [0; Isolate::kUseCounterFeatureCount as usize];
        *global_use_counts.p() = &raw mut use_counts as *mut i32;
        Isolate::SetUseCounterCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(MockUseCounterCallback),
        );
        let Namespace = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810 { this_: this };
        let Get = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822 { this_: this };
        let star = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export * from 'export default 1; export const a = 2;';".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    star,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(star, \"default\")->IsUndefined()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[kCounter]");
        // Non-default export
        use_counts[187] = 0;
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    star,
                    c"missing".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(star, \"missing\")->IsUndefined()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // Explicit default export
        use_counts[187] = 0;
        let own_default = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export * from 'export default 1;'; export default 2;".as_ptr(),
        );
        rt::check!(
            !Value::IsUndefined(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    own_default,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"!Get(own_default, \"default\")->IsUndefined()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // No `export * from`
        use_counts[187] = 0;
        let no_star = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export const a = 1;".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    no_star,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(no_star, \"default\")->IsUndefined()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // `export * as ns from` is not `export * from`
        use_counts[187] = 0;
        let star_as = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export * as ns from 'export default 1;';".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    star_as,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(star_as, \"default\")->IsUndefined()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // `export {a} from` is not `export * from`
        use_counts[187] = 0;
        let indirect = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"export {a} from 'export const a = 1;';".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    indirect,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(indirect, \"default\")->IsUndefined()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // A synthetic module (e.g. a JSON module) has no `export * from`.
        use_counts[187] = 0;
        let synthetic = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"synthetic".as_ptr(),
            ),
            &span_const_Local_String_::__Cr_new_3936d(),
            ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1865::to_fn(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1865 { _empty: 0 },
            ),
            Local::<Data>::new(),
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local::<Module>::op_arrow(&raw const synthetic),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"synthetic ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
            Local::<Module>::op_arrow(&raw const synthetic),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let synthetic_ns = MaybeLocal::<Object>::ToLocalChecked(&mut Value::ToObject(
            Local::<Value>::op_arrow(&Module::GetModuleNamespace(
                Local::<Module>::op_arrow(&raw const synthetic),
                module_import_phase::kEvaluation,
            )),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    synthetic_ns,
                    c"default".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(synthetic_ns, \"default\")->IsUndefined()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // `ns.default` access in the module code itself
        use_counts[187] = 0;
        let direct = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"import * as ns from 'export * from \"export default 1;\";';export const result = ns.default;".as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    direct,
                    c"result".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(direct, \"result\")->IsUndefined()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"1 == use_counts[kCounter]");
        // Computed property access
        use_counts[187] = 0;
        let computed = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"import * as ns from 'export * from \"export default 1;\";';export const result = ns['defa' + 'ult'];"
                .as_ptr(),
        );
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(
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
            Value::IsFalse(Local::<Value>::op_arrow(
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
            Value::IsFalse(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    has_other,
                    c"result".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(has_other, \"result\")->IsFalse()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // `"default" in` but with no `export * from`
        use_counts[187] = 0;
        let has_no_star = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(
            &raw const Namespace,
            c"import * as ns from 'export const a = 1;';export const result = 'default' in ns;".as_ptr(),
        );
        rt::check!(
            Value::IsFalse(Local::<Value>::op_arrow(
                &ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1822::call(
                    &raw const Get,
                    has_no_star,
                    c"result".as_ptr()
                )
            )),
            V8_Fatal,
            c"Get(has_no_star, \"result\")->IsFalse()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[187]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[kCounter]");
        // On the prototype chain
        use_counts[187] = 0;
        let proto = ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810::call(&raw const Namespace, c"import * as ns from 'export * from \"export default 1;\";';export const result = Object.create(ns).default;".as_ptr());
        rt::check!(
            Value::IsUndefined(Local::<Value>::op_arrow(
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1802,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1802,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1802,
            ),
            __Cr_unique_ptr_a744_ba744::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ExportStarMissingDefaultUseCounter_Test>>(
                    TestFactoryImpl::<ModuleTest_ExportStarMissingDefaultUseCounter_Test>::internal_new_63a82(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ExportStarMissingDefaultUseCounter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

impl ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1810 {
    #[inline]
    pub unsafe fn call(this: *const Self, source_text: *const i8) -> Local<Object> {
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"file.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                source_text,
            ),
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    (*this).this_ as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(CompileSpecifierAsModuleResolveCallback_plain),
                None
            )),
            V8_Fatal,
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                (*this).this_ as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        ));
        MaybeLocal::<Object>::ToLocalChecked(&mut Value::ToObject(
            Local::<Value>::op_arrow(&Module::GetModuleNamespace(
                Local::<Module>::op_arrow(&raw const module),
                module_import_phase::kEvaluation,
            )),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                (*this).this_ as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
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
    pub unsafe fn call(this: *const Self, ns: Local<Object>, name: *const i8) -> Local<Value> {
        MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const ns),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                (*this).this_ as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    (*this).this_ as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    name,
                ),
            ),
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
    pub unsafe fn __invoke(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        Self::call(std::ptr::null::<Self>(), context, module)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize) -> MaybeLocal<Promise>> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        let resolver = MaybeLocal::<Promise_Resolver>::ToLocalChecked(&mut Promise_Resolver::New(context));
        Maybe::<bool>::v8_ToChecked_const_dd023(&Promise_Resolver::Resolve(
            Local::<Promise_Resolver>::op_arrow(&raw const resolver),
            context,
            Local::<Value>::new_T_373::<Primitive>(Undefined(Isolate::GetCurrent())),
        ));
        MaybeLocal::<Promise>::v8_new_T_741_65e77(Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(
            &raw const resolver,
        )))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ExportStarMissingDefaultUseCounter_Test_TestBody_Lambda_1865 {
    pub _empty: u8,
}

// Evaluating a deferred module from inside an embedder API callback must not
// leave the module's exception pending on the isolate while the top-level
// capability is rejected. V8 calls HostPromiseRejectionTracker from that
// rejection, and the host is entitled to call back into V8 -- including into
// paths that assert no exception is pending. See crbug.com/550083806.

pub static deferred_throwing_dependency: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_deferred_throwing_dependency() {
    rt::at_exit!(deferred_throwing_dependency.p());
}

pub unsafe fn ResolveDeferredThrowingDependency(
    context: Local<Context>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
        deferred_throwing_dependency.p() as *const PersistentBase<Module>,
        Isolate::GetCurrent(),
    ))
}

pub unsafe fn ResolveDeferredThrowingDependency_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
    ResolveDeferredThrowingDependency(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub static deferred_rejections_reported: rt::Global<i32> = rt::Global::new(0);

/// Models what an embedder does from its rejection hook: build an Error, which
/// enters a no-exception API scope and captures a stack trace over the frames
/// that are still live -- here, including the API callback below.
pub unsafe fn RecordRejectionAndBuildError(message: PromiseRejectMessage) {
    if PromiseRejectMessage::GetEvent(&raw const message) != kPromiseRejectWithNoHandler {
        return;
    }
    *deferred_rejections_reported.p() = (*deferred_rejections_reported.p()).wrapping_add(1);
    let isolate = Isolate::GetCurrent();
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    Exception::Error(
        String_::NewFromUtf8Literal_i8_array_ref::<9, 9>(
            isolate,
            c"rejected".as_ptr() as *const [i8; 9],
            new_string_type::kNormal,
        ),
        Local::<Value>::new(),
    );
}

/// An API callback that stringifies its argument. Calling it leaves an
/// API callback exit frame on the stack for the stack walk above to summarize.
pub unsafe fn StringifyCallback(info: *const FunctionCallbackInfo<Value>) {
    let mut unused = Local::<String_>::new();
    // Deliberately ignore failure: the point is that ToString evaluates the
    // deferred module, which throws.
    MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
        &Value::ToString(
            Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)),
            Isolate::GetCurrentContext(Isolate::GetCurrent()),
        ),
        &raw mut unused,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_DeferredModuleRejectionInsideApiCallback_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_DeferredModuleRejectionInsideApiCallback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(defer_imports, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(defer_imports, &raw mut (*v8_flags.p()).js_defer_import_eval, true);
        let _defer_imports = rt::guard(defer_imports);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        *deferred_rejections_reported.p() = 0;
        Isolate::SetPromiseRejectCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(RecordRejectionAndBuildError),
        );
        // Install the API callback as a global function.
        let tmpl = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(StringifyCallback),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>)))), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Local::<Value>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"stringify".as_ptr())), Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const tmpl), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>)))))), V8_Fatal, c"context() ->Global() ->Set(context(), NewString(\"stringify\"), tmpl->GetFunction(context()).ToLocalChecked()) .FromJust()");
        // The dependency throws a primitive, so the rejection value is not already a
        // native Error and the host hook has to fabricate one.
        let dependency_origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"dependency.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut dependency_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"throw 123;".as_ptr(),
            ),
            &raw const dependency_origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _dependency_source = rt::guard(&raw mut dependency_source);
        let dependency = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut dependency_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
            deferred_throwing_dependency.p() as *mut PersistentBase<Module>,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw const dependency,
        );
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"test.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"import defer * as ns from 'dependency.js';\nglobalThis.threw = false;\ntry { stringify(ns); } catch (e) { globalThis.threw = e; }\n".as_ptr()), &raw const origin, std::ptr::null_mut::<ScriptCompiler_CachedData>(), std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>());
        let _source = rt::guard(&raw mut source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveDeferredThrowingDependency_plain),
                None
            )),
            V8_Fatal,
            c"module->InstantiateModule(context(), ResolveDeferredThrowingDependency) .FromJust()"
        );
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            rt::check!(
                !Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const module),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    )
                )
                .IsEmpty(),
                V8_Fatal,
                c"!module->Evaluate(context()).IsEmpty()"
            );
            rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
        }
        // The rejection reached the host hook...
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *deferred_rejections_reported.p());
        rt::check!(_cmp, V8_Fatal, c"1 == deferred_rejections_reported");
        // ...the deferred module ran and is errored...
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kErrored,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const dependency)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == dependency->GetStatus()");
        // ...and the exception surfaced to JS through the API callback unchanged.
        let threw = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"threw".as_ptr(),
                ),
            ),
        ));
        rt::check!(Value::IsNumber(Local::<Value>::op_arrow(&raw const threw)), V8_Fatal, c"threw->IsNumber()");
        let _cmp =
            CmpEQImpl_i32_f64(123, Number::Value(Local::<Number>::op_arrow(&threw.v8_As_const_432_fa655::<Number>())));
        rt::check!(_cmp, V8_Fatal, c"123 == threw.As<v8::Number>()->Value()");
        PersistentBase::<Module>::Reset(deferred_throwing_dependency.p() as *mut PersistentBase<Module>);
        Isolate::SetPromiseRejectCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            None,
        );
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
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1974,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1974,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1974,
            ),
            unique_ptr_653c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_DeferredModuleRejectionInsideApiCallback_Test>>(
                    TestFactoryImpl::<ModuleTest_DeferredModuleRejectionInsideApiCallback_Test>::internal_new_86c45(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_DeferredModuleRejectionInsideApiCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static errored_synthetic_dependency: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_errored_synthetic_dependency() {
    rt::at_exit!(errored_synthetic_dependency.p());
}

pub unsafe fn ResolveErroredSyntheticDependency(
    context: Local<Context>,
    specifier: Local<String_>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
        errored_synthetic_dependency.p() as *const PersistentBase<Module>,
        Isolate::GetCurrent(),
    ))
}

pub unsafe fn ResolveErroredSyntheticDependency_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
    ResolveErroredSyntheticDependency(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub static synthetic_unhandled_rejections: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn CountSyntheticUnhandledRejections(message: PromiseRejectMessage) {
    if PromiseRejectMessage::GetEvent(&raw const message) == kPromiseRejectWithNoHandler {
        *synthetic_unhandled_rejections.p() = (*synthetic_unhandled_rejections.p()).wrapping_add(1);
    } else if PromiseRejectMessage::GetEvent(&raw const message) == kPromiseHandlerAddedAfterReject {
        *synthetic_unhandled_rejections.p() = (*synthetic_unhandled_rejections.p()).wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ErroredSyntheticModuleDependency_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleTest_ErroredSyntheticModuleDependency_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(defer_imports, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(defer_imports, &raw mut (*v8_flags.p()).js_defer_import_eval, true);
        let _defer_imports = rt::guard(defer_imports);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        *synthetic_unhandled_rejections.p() = 0;
        Isolate::SetPromiseRejectCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(CountSyntheticUnhandledRejections),
        );
        let mut export_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"x".as_ptr(),
        );
        let synthetic = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"errored_synthetic".as_ptr(),
            ),
            &span_const_Local_String_::__Cr_new_T_usize_439_87c3f(&raw mut export_name, 1),
            ModuleTest_ErroredSyntheticModuleDependency_Test_TestBody_Lambda::to_fn(
                &ModuleTest_ErroredSyntheticModuleDependency_Test_TestBody_Lambda { _empty: 0 },
            ),
            Local::<Data>::new(),
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_eb3c7(
                Local::<Module>::op_arrow(&raw const synthetic),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveModuleByIndexUnreachableCallback_plain),
                None
            )),
            V8_Fatal,
            c"synthetic ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            rt::check!(
                Module::Evaluate(
                    Local::<Module>::op_arrow(&raw const synthetic),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    )
                )
                .IsEmpty(),
                V8_Fatal,
                c"synthetic->Evaluate(context()).IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kErrored,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const synthetic)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == synthetic->GetStatus()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *synthetic_unhandled_rejections.p());
        rt::check!(_cmp, V8_Fatal, c"0 == synthetic_unhandled_rejections");
        PersistentBase::<Module>::v8_Reset_Isolate_ptr_T_465_379b9(
            errored_synthetic_dependency.p() as *mut PersistentBase<Module>,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw const synthetic,
        );
        let origin = ModuleOrigin(
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"importer.js".as_ptr(),
                ),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"import 'errored_synthetic';\n".as_ptr(),
            ),
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let importer = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const importer),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(ResolveErroredSyntheticDependency_plain),
                None
            )),
            V8_Fatal,
            c"importer->InstantiateModule(context(), ResolveErroredSyntheticDependency) .FromJust()"
        );
        let eval_result =
            Local::<Value>::new_T_373::<Promise>(MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
                Local::<Module>::op_arrow(&raw const importer),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )));
        let promise = eval_result.v8_As_const_432_fa655::<Promise>();
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Module::kErrored,
            Module::GetStatus(Local::<Module>::op_arrow(&raw const importer)),
        );
        rt::check!(_cmp, V8_Fatal, c"Module::kErrored == importer->GetStatus()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::kRejected,
            Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
        );
        rt::check!(_cmp, V8_Fatal, c"Promise::kRejected == promise->State()");
        let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
            &Module::GetException(Local::<Module>::op_arrow(&raw const synthetic)),
            &Module::GetException(Local::<Module>::op_arrow(&raw const importer)),
        );
        rt::check!(_cmp, V8_Fatal, c"synthetic->GetException() == importer->GetException()");
        // Only the outer importer's top-level capability remains unhandled;
        // EvaluateModuleSync marks the synthetic module's capability as handled when
        // converting its rejection into a throw.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *synthetic_unhandled_rejections.p());
        rt::check!(_cmp, V8_Fatal, c"1 == synthetic_unhandled_rejections");
        // Re-evaluating the errored synthetic module returns the cached capability
        // without materializing a second rejected promise.
        let synthetic_promise = MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
            Local::<Module>::op_arrow(&raw const synthetic),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ))
        .v8_As_const_432_aaad3();
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::kRejected,
            Promise::State(Local::<Promise>::op_arrow(&raw const synthetic_promise)),
        );
        rt::check!(_cmp, V8_Fatal, c"Promise::kRejected == synthetic_promise->State()");
        let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
            &Module::GetException(Local::<Module>::op_arrow(&raw const synthetic)),
            &Promise::Result_(Local::<Promise>::op_arrow(&raw const synthetic_promise)),
        );
        rt::check!(_cmp, V8_Fatal, c"synthetic->GetException() == synthetic_promise->Result()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *synthetic_unhandled_rejections.p());
        rt::check!(_cmp, V8_Fatal, c"1 == synthetic_unhandled_rejections");
        PersistentBase::<Module>::Reset(errored_synthetic_dependency.p() as *mut PersistentBase<Module>);
        Isolate::SetPromiseRejectCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            None,
        );
    }
}

pub static ModuleTest_ErroredSyntheticModuleDependency_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleTest_ErroredSyntheticModuleDependency_Test_test_info_() {
    *ModuleTest_ErroredSyntheticModuleDependency_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_45a0);
        string::ctor_0(t_1.p(), c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2048,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                2048,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                2048,
            ),
            unique_ptr_45a0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ModuleTest_ErroredSyntheticModuleDependency_Test>>(
                    TestFactoryImpl::<ModuleTest_ErroredSyntheticModuleDependency_Test>::internal_new_aad5c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTest_ErroredSyntheticModuleDependency_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

impl ModuleTest_ErroredSyntheticModuleDependency_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        Self::call(std::ptr::null::<Self>(), context, module)
    }

    pub unsafe fn __invoke_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize, usize) -> MaybeLocal<Promise>> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, context: Local<Context>, module: Local<Module>) -> MaybeLocal<Promise> {
        let isolate = Isolate::GetCurrent();
        // Re-entrantly evaluating a kEvaluating synthetic module via its
        // deferred namespace must fail ReadyForSyncExecution with a TypeError.
        {
            rt::local!(reentrant_catch, TryCatch);
            TryCatch::ctor(reentrant_catch, isolate);
            let _reentrant_catch = rt::guard(reentrant_catch);
            let deferred_ns =
                Module::GetModuleNamespace(Local::<Module>::op_arrow(&raw const module), module_import_phase::kDefer)
                    .v8_As_const_432_fa655::<Object>();
            rt::check!(
                Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const deferred_ns),
                    context,
                    Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<2, 2>(
                        isolate,
                        c"x".as_ptr() as *const [i8; 2],
                        new_string_type::kNormal
                    ))
                )
                .IsEmpty(),
                V8_Fatal,
                c"deferred_ns ->Get(context, String::NewFromUtf8Literal(isolate, \"x\")) .IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(reentrant_catch), V8_Fatal, c"reentrant_catch.HasCaught()");
        }
        Isolate::ThrowException(
            isolate,
            Exception::Error(
                String_::NewFromUtf8Literal_i8_array_ref::<21, 21>(
                    isolate,
                    c"synthetic eval error".as_ptr() as *const [i8; 21],
                    new_string_type::kNormal,
                ),
                Local::<Value>::new(),
            ),
        );
        MaybeLocal::<Promise>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTest_ErroredSyntheticModuleDependency_Test_TestBody_Lambda {
    pub _empty: u8,
}
