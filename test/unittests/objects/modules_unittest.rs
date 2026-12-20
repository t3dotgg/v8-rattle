// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/modules-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, Maybe};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Int32, NewStringType, Number, Primitive, String, Utf8Value, null, true_, undefined};
use crate::include::v8_promise::{Promise, PromiseRejectEvent, PromiseRejectMessage, PromiseResolver, PromiseState};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, Location, Module, ModuleRequest, ModuleStatus, NoCacheReason, ScriptCompiler,
    ScriptCompilerSource,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::memory::{
    UniquePtrModuleTestAsyncEvaluatingInEvaluateEntryPointTest,
    UniquePtrModuleTestDeferredModuleRejectionInsideApiCallbackTest,
    UniquePtrModuleTestErroredSyntheticModuleDependencyTest, UniquePtrModuleTestExportStarMissingDefaultUseCounterTest,
    UniquePtrModuleTestHasTopLevelAwaitTest, UniquePtrModuleTestIsGraphAsyncImportSourceTest,
    UniquePtrModuleTestIsGraphAsyncTopLevelAwaitTest, UniquePtrModuleTestModuleEvaluationCompletion1Test,
    UniquePtrModuleTestModuleEvaluationCompletion2Test, UniquePtrModuleTestModuleEvaluationError1Test,
    UniquePtrModuleTestModuleEvaluationError2Test, UniquePtrModuleTestModuleEvaluationTest,
    UniquePtrModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest,
    UniquePtrModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest,
    UniquePtrModuleTestModuleEvaluationTopLevelAwaitErrorTest, UniquePtrModuleTestModuleEvaluationTopLevelAwaitTest,
    UniquePtrModuleTestModuleInstantiationByIndexFailureTest, UniquePtrModuleTestModuleInstantiationByIndexTest,
    UniquePtrModuleTestModuleInstantiationByIndexWithSourceFaliureTest,
    UniquePtrModuleTestModuleInstantiationByIndexWithSourceTest, UniquePtrModuleTestModuleInstantiationFailures1Test,
    UniquePtrModuleTestModuleInstantiationFailures2Test,
    UniquePtrModuleTestModuleInstantiationWithImportAttributesTest, UniquePtrModuleTestModuleNamespaceTest,
    UniquePtrModuleTestResetGraphWithSourcePhaseImportTest,
    UniquePtrModuleTestSourceTextModuleGetResourceNameInErrorTest,
    UniquePtrModuleTestSourceTextModuleGetResourceNameNonStringTest,
    UniquePtrModuleTestSourceTextModuleGetResourceNameTest,
    UniquePtrModuleTestSyntheticModuleGetResourceNameInErrorTest,
    UniquePtrModuleTestSyntheticModuleGetResourceNameTest, UniquePtrModuleTestTerminateExecutionTopLevelAwaitAsyncTest,
    UniquePtrModuleTestTerminateExecutionTopLevelAwaitSyncTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::{add_str, add_str_string, string};
use crate::lib::vector::VectorModuleGlobal;
use crate::src::base::logging::{
    check, check_eq, check_eq_4, check_le, check_le_2, cmp_eq_impl_local, cmp_eq_impl_local_2, unreachable, v8_fatal,
};
use crate::src::copies::base::logging::{cmp_eq_impl_f64, cmp_eq_impl_module_import_phase, cmp_eq_impl_promise_state};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_module_status;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_value;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::to_string_usize;

pub unsafe fn module_origin(resource_name: Local<Value>, isolate: *mut Isolate) -> ScriptOrigin {
    rt::local!(
        origin = ScriptOrigin::construct(
            resource_name,
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            true,
            Local::<Data>::new()
        )
    );
    *origin
}

pub static DEP1_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_dep1_global() {
    rt::at_exit!(DEP1_GLOBAL.p());
}

pub static DEP2_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_dep2_global() {
    rt::at_exit!(DEP2_GLOBAL.p());
}

pub unsafe fn resolve_callback(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    check_eq!(
        0,
        FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes)),
        c"0 == import_attributes->Length()"
    );
    let isolate = Isolate::get_current();
    if Value::strict_equals(
        Local::<String>::arrow(&raw const specifier) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"./dep1.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            DEP1_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::strict_equals(
        Local::<String>::arrow(&raw const specifier) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"./dep2.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            DEP2_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else {
        Isolate::throw_exception(
            isolate,
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                c"boom".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
        );
        MaybeLocal::<Module>::new()
    }
}

pub unsafe fn resolve_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
    resolve_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationFailures1Test {
    pub base: TestWithContext,
}

impl ModuleTestModuleInstantiationFailures1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let mut module: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import './foo.js';\nexport {} from './bar.js';".as_ptr(),
            );
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::get_module_requests(Local::<Module>::arrow(&raw const module));
            check_eq!(
                2,
                FixedArray::length(Local::<FixedArray>::arrow(&raw const module_requests)),
                c"2 == module_requests->Length()"
            );
            check!(
                Data::is_module_request(Local::<Data>::arrow(&FixedArray::get(
                    Local::<FixedArray>::arrow(&raw const module_requests),
                    0
                ))),
                c"module_requests->Get(0)->IsModuleRequest()"
            );
            let module_request_0 =
                FixedArray::get(Local::<FixedArray>::arrow(&raw const module_requests), 0).as_module_request();
            check!(
                Value::strict_equals(
                    Local::<String>::arrow(&TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"./foo.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::from_local(ModuleRequest::get_specifier(Local::<ModuleRequest>::arrow(
                        &raw const module_request_0
                    )))
                ),
                c"NewString(\"./foo.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let mut offset =
                ModuleRequest::get_source_offset(Local::<ModuleRequest>::arrow(&raw const module_request_0));
            check_eq!(7, offset, c"7 == offset");
            let mut loc = Module::source_offset_to_location(Local::<Module>::arrow(&raw const module), offset);
            check_eq!(0, Location::get_line_number(&raw mut loc), c"0 == loc.GetLineNumber()");
            check_eq!(7, Location::get_column_number(&raw mut loc), c"7 == loc.GetColumnNumber()");
            check_eq!(
                0,
                FixedArray::length(Local::<FixedArray>::arrow(&ModuleRequest::get_import_attributes(Local::<
                    ModuleRequest,
                >::arrow(
                    &raw const module_request_0
                )))),
                c"0 == module_request_0->GetImportAttributes()->Length()"
            );
            check!(
                Data::is_module_request(Local::<Data>::arrow(&FixedArray::get(
                    Local::<FixedArray>::arrow(&raw const module_requests),
                    1
                ))),
                c"module_requests->Get(1)->IsModuleRequest()"
            );
            let module_request_1 =
                FixedArray::get(Local::<FixedArray>::arrow(&raw const module_requests), 1).as_module_request();
            check!(
                Value::strict_equals(
                    Local::<String>::arrow(&TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"./bar.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::from_local(ModuleRequest::get_specifier(Local::<ModuleRequest>::arrow(
                        &raw const module_request_1
                    )))
                ),
                c"NewString(\"./bar.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
            offset = ModuleRequest::get_source_offset(Local::<ModuleRequest>::arrow(&raw const module_request_1));
            check_eq!(34, offset, c"34 == offset");
            loc = Module::source_offset_to_location(Local::<Module>::arrow(&raw const module), offset);
            check_eq!(1, Location::get_line_number(&raw mut loc), c"1 == loc.GetLineNumber()");
            check_eq!(15, Location::get_column_number(&raw mut loc), c"15 == loc.GetColumnNumber()");
            check_eq!(
                0,
                FixedArray::length(Local::<FixedArray>::arrow(&ModuleRequest::get_import_attributes(Local::<
                    ModuleRequest,
                >::arrow(
                    &raw const module_request_1
                )))),
                c"0 == module_request_1->GetImportAttributes()->Length()"
            );
        }
        // Instantiation should fail.
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            check!(
                Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(resolve_callback_plain),
                    None
                )
                .is_nothing(),
                c"module->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(TryCatch::has_caught(inner_try_catch), c"inner_try_catch.HasCaught()");
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&TryCatch::exception(inner_try_catch)),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        // Start over again...
        {
            let source_text = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import './dep1.js';\nexport {} from './bar.js';".as_ptr(),
            );
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
        }
        // dep1.js
        {
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, rt::EMPTY.as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"dep1.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let dep1 = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                DEP1_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const dep1,
            );
        }
        // Instantiation should fail because a sub-module fails to resolve.
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            check!(
                Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(resolve_callback_plain),
                    None
                )
                .is_nothing(),
                c"module->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(TryCatch::has_caught(inner_try_catch), c"inner_try_catch.HasCaught()");
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&TryCatch::exception(inner_try_catch)),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        PersistentBase::<Module>::reset(DEP1_GLOBAL.p() as *mut PersistentBase<Module>);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleInstantiationFailures1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 65)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 65), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 65), UniquePtrModuleTestModuleInstantiationFailures1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleInstantiationFailures1Test>, UniquePtrModuleTestModuleInstantiationFailures1Test>(TestFactoryImpl::<ModuleTestModuleInstantiationFailures1Test>::new_module_test_module_instantiation_failures1_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleInstantiationFailures1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_INSTANTIATION_FAILURES1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationFailures1TestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleInstantiationFailures1Test),
    pub delete: unsafe fn(*mut ModuleTestModuleInstantiationFailures1Test),
    pub set_up: unsafe fn(*mut ModuleTestModuleInstantiationFailures1Test),
    pub tear_down: unsafe fn(*mut ModuleTestModuleInstantiationFailures1Test),
    pub test_body: unsafe fn(*mut ModuleTestModuleInstantiationFailures1Test),
    pub setup: unsafe fn(*mut ModuleTestModuleInstantiationFailures1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_INSTANTIATION_FAILURES1_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleInstantiationFailures1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleInstantiationFailures1TestVtable {
        destroy: ModuleTestModuleInstantiationFailures1Test::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleInstantiationFailures1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleInstantiationFailures1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static FOO_MODULE_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_foo_module_global() {
    rt::at_exit!(FOO_MODULE_GLOBAL.p());
}

pub static BAR_MODULE_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_bar_module_global() {
    rt::at_exit!(BAR_MODULE_GLOBAL.p());
}

pub unsafe fn resolve_callback_with_import_attributes(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let isolate = Isolate::get_current();
    if Value::strict_equals(
        Local::<String>::arrow(&raw const specifier) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"./foo.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        check_eq!(
            0,
            FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes)),
            c"0 == import_attributes->Length()"
        );
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            FOO_MODULE_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::strict_equals(
        Local::<String>::arrow(&raw const specifier) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"./bar.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        check_eq!(
            3,
            FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes)),
            c"3 == import_attributes->Length()"
        );
        let attribute_key =
            FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes), 0).as_value().as_string();
        check!(
            Value::strict_equals(
                Local::<String>::arrow(&MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    c"a".as_ptr(),
                    NewStringType::Normal,
                    -1
                ))) as *const Value,
                Local::<Value>::from_local(attribute_key)
            ),
            c"String::NewFromUtf8(isolate, \"a\") .ToLocalChecked() ->StrictEquals(attribute_key)"
        );
        let attribute_value =
            FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes), 1).as_value().as_string();
        check!(
            Value::strict_equals(
                Local::<String>::arrow(&MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    c"b".as_ptr(),
                    NewStringType::Normal,
                    -1
                ))) as *const Value,
                Local::<Value>::from_local(attribute_value)
            ),
            c"String::NewFromUtf8(isolate, \"b\") .ToLocalChecked() ->StrictEquals(attribute_value)"
        );
        let attribute_source_offset_object =
            FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes), 2);
        let attribute_source_offset_int32 = MaybeLocal::<Int32>::to_local_checked(&mut Value::to_int32(
            Local::<Value>::arrow(&attribute_source_offset_object.as_value()),
            context,
        ));
        let attribute_source_offset = Int32::value(Local::<Int32>::arrow(&raw const attribute_source_offset_int32));
        check_eq!(61, attribute_source_offset, c"61 == attribute_source_offset");
        let mut loc =
            Module::source_offset_to_location(Local::<Module>::arrow(&raw const referrer), attribute_source_offset);
        check_eq!(1, Location::get_line_number(&raw mut loc), c"1 == loc.GetLineNumber()");
        check_eq!(33, Location::get_column_number(&raw mut loc), c"33 == loc.GetColumnNumber()");
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            BAR_MODULE_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else {
        Isolate::throw_exception(
            isolate,
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                c"boom".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
        );
        MaybeLocal::<Module>::new()
    }
}

pub unsafe fn resolve_callback_with_import_attributes_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
    resolve_callback_with_import_attributes(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationWithImportAttributesTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleInstantiationWithImportAttributesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let prev_import_attributes = V8_FLAGS.harmony_import_attributes.to_bool();
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).harmony_import_attributes, true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let module: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import './foo.js' with { };\nexport {} from './bar.js' with { a: 'b' };".as_ptr(),
            );
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::get_module_requests(Local::<Module>::arrow(&raw const module));
            check_eq!(
                2,
                FixedArray::length(Local::<FixedArray>::arrow(&raw const module_requests)),
                c"2 == module_requests->Length()"
            );
            let module_request_0 =
                FixedArray::get(Local::<FixedArray>::arrow(&raw const module_requests), 0).as_module_request();
            check!(
                Value::strict_equals(
                    Local::<String>::arrow(&TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"./foo.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::from_local(ModuleRequest::get_specifier(Local::<ModuleRequest>::arrow(
                        &raw const module_request_0
                    )))
                ),
                c"NewString(\"./foo.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let mut offset =
                ModuleRequest::get_source_offset(Local::<ModuleRequest>::arrow(&raw const module_request_0));
            check_eq!(7, offset, c"7 == offset");
            let mut loc = Module::source_offset_to_location(Local::<Module>::arrow(&raw const module), offset);
            check_eq!(0, Location::get_line_number(&raw mut loc), c"0 == loc.GetLineNumber()");
            check_eq!(7, Location::get_column_number(&raw mut loc), c"7 == loc.GetColumnNumber()");
            check_eq!(
                0,
                FixedArray::length(Local::<FixedArray>::arrow(&ModuleRequest::get_import_attributes(Local::<
                    ModuleRequest,
                >::arrow(
                    &raw const module_request_0
                )))),
                c"0 == module_request_0->GetImportAttributes()->Length()"
            );
            let module_request_1 =
                FixedArray::get(Local::<FixedArray>::arrow(&raw const module_requests), 1).as_module_request();
            check!(
                Value::strict_equals(
                    Local::<String>::arrow(&TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"./bar.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::from_local(ModuleRequest::get_specifier(Local::<ModuleRequest>::arrow(
                        &raw const module_request_1
                    )))
                ),
                c"NewString(\"./bar.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
            offset = ModuleRequest::get_source_offset(Local::<ModuleRequest>::arrow(&raw const module_request_1));
            check_eq!(43, offset, c"43 == offset");
            loc = Module::source_offset_to_location(Local::<Module>::arrow(&raw const module), offset);
            check_eq!(1, Location::get_line_number(&raw mut loc), c"1 == loc.GetLineNumber()");
            check_eq!(15, Location::get_column_number(&raw mut loc), c"15 == loc.GetColumnNumber()");
            let import_attributes_1 =
                ModuleRequest::get_import_attributes(Local::<ModuleRequest>::arrow(&raw const module_request_1));
            check_eq!(
                3,
                FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes_1)),
                c"3 == import_attributes_1->Length()"
            );
            let attribute_key =
                FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes_1), 0).as_string();
            check!(
                Value::strict_equals(
                    Local::<String>::arrow(&TestWithIsolate::new_string(this as *mut TestWithIsolate, c"a".as_ptr()))
                        as *const Value,
                    Local::<Value>::from_local(attribute_key)
                ),
                c"NewString(\"a\")->StrictEquals(attribute_key)"
            );
            let attribute_value =
                FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes_1), 1).as_string();
            check!(
                Value::strict_equals(
                    Local::<String>::arrow(&TestWithIsolate::new_string(this as *mut TestWithIsolate, c"b".as_ptr()))
                        as *const Value,
                    Local::<Value>::from_local(attribute_value)
                ),
                c"NewString(\"b\")->StrictEquals(attribute_value)"
            );
            let attribute_source_offset = Int32::value(Local::<Int32>::arrow(
                &FixedArray::get(Local::<FixedArray>::arrow(&raw const import_attributes_1), 2).as_int32(),
            ));
            check_eq!(61, attribute_source_offset, c"61 == attribute_source_offset");
            loc = Module::source_offset_to_location(Local::<Module>::arrow(&raw const module), attribute_source_offset);
            check_eq!(1, Location::get_line_number(&raw mut loc), c"1 == loc.GetLineNumber()");
            check_eq!(33, Location::get_column_number(&raw mut loc), c"33 == loc.GetColumnNumber()");
        }
        // foo.js
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"Object.expando = 40".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"foo.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let foo_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                FOO_MODULE_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const foo_module,
            );
        }
        // bar.js
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"Object.expando += 2".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"bar.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let bar_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                BAR_MODULE_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const bar_module,
            );
        }
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_callback_with_import_attributes_plain),
                None
            )),
            c"module->InstantiateModule(context(), ResolveCallbackWithImportAttributes) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        let mut result = MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Evaluated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise = Local::<Promise>::cast(MaybeLocal::<Value>::to_local_checked(&raw mut result));
        let _cmp = cmp_eq_impl_promise_state(
            Promise::state(Local::<Promise>::arrow(&raw const promise)),
            PromiseState::Fulfilled,
        );
        rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kFulfilled");
        check!(
            Value::is_undefined(Local::<Value>::arrow(&Promise::result(Local::<Promise>::arrow(&raw const promise)))),
            c"promise->Result()->IsUndefined()"
        );
        // TODO(v8:12781): One is_int32 matcher be added in
        // gmock-support.h, we could use is_int32 to replace
        // this.
        let res = TestWithIsolate::run_js(this as *mut TestWithIsolate, c"Object.expando".as_ptr());
        check!(Value::is_int32(Local::<Value>::arrow(&raw const res)), c"res->IsInt32()");
        check_eq!(
            42,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const res),
                TestWithContext::context(this as *const TestWithContext)
            )),
            c"42 == res->Int32Value(context()).FromJust()"
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).harmony_import_attributes, prev_import_attributes);
        PersistentBase::<Module>::reset(FOO_MODULE_GLOBAL.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::reset(BAR_MODULE_GLOBAL.p() as *mut PersistentBase<Module>);
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_WITH_IMPORT_ATTRIBUTES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_with_import_attributes_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_WITH_IMPORT_ATTRIBUTES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ModuleInstantiationWithImportAttributes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                191,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrModuleTestModuleInstantiationWithImportAttributesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ModuleTestModuleInstantiationWithImportAttributesTest>,
                    UniquePtrModuleTestModuleInstantiationWithImportAttributesTest,
                >(TestFactoryImpl::<
                    ModuleTestModuleInstantiationWithImportAttributesTest,
                >::new_module_test_module_instantiation_with_import_attributes_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTestModuleInstantiationWithImportAttributesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_MODULE_INSTANTIATION_WITH_IMPORT_ATTRIBUTES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationWithImportAttributesTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleInstantiationWithImportAttributesTest),
    pub delete: unsafe fn(*mut ModuleTestModuleInstantiationWithImportAttributesTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleInstantiationWithImportAttributesTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleInstantiationWithImportAttributesTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleInstantiationWithImportAttributesTest),
    pub setup:
        unsafe fn(*mut ModuleTestModuleInstantiationWithImportAttributesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_INSTANTIATION_WITH_IMPORT_ATTRIBUTES_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleInstantiationWithImportAttributesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleInstantiationWithImportAttributesTestVtable {
        destroy: ModuleTestModuleInstantiationWithImportAttributesTest::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleInstantiationWithImportAttributesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleInstantiationWithImportAttributesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationFailures2Test {
    pub base: TestWithContext,
}

impl ModuleTestModuleInstantiationFailures2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        // root1.js
        let root: Local<Module> = {
            let source_text = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import './dep1.js'; import './dep2.js'".as_ptr(),
            );
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"root1.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
        };
        // dep1.js
        let dep1: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"export let x = 42".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"dep1.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            dep1 = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                DEP1_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const dep1,
            );
        }
        // dep2.js
        let mut dep2: Local<Module>;
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"import {foo} from './dep3.js'".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"dep2.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            dep2 = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                DEP2_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const dep2,
            );
        }
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            check!(
                Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const root),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(resolve_callback_plain),
                    None
                )
                .is_nothing(),
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(TryCatch::has_caught(inner_try_catch), c"inner_try_catch.HasCaught()");
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&TryCatch::exception(inner_try_catch)),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const root)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == root->GetStatus()");
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const dep1)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == dep1->GetStatus()");
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const dep2)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == dep2->GetStatus()");
        }
        // Change dep2.js
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"import {foo} from './dep2.js'".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"dep2.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            dep2 = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                DEP2_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const dep2,
            );
        }
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            check!(
                Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const root),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(resolve_callback_plain),
                    None
                )
                .is_nothing(),
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(TryCatch::has_caught(inner_try_catch), c"inner_try_catch.HasCaught()");
            check!(
                !Value::strict_equals(
                    Local::<Value>::arrow(&TryCatch::exception(inner_try_catch)),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"!inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const root)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == root->GetStatus()");
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Instantiated,
                Module::get_status(Local::<Module>::arrow(&raw const dep1)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == dep1->GetStatus()");
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const dep2)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == dep2->GetStatus()");
        }
        // Change dep2.js again
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"import {foo} from './dep3.js'".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"dep2.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            dep2 = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                DEP2_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const dep2,
            );
        }
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            check!(
                Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const root),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(resolve_callback_plain),
                    None
                )
                .is_nothing(),
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(TryCatch::has_caught(inner_try_catch), c"inner_try_catch.HasCaught()");
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&TryCatch::exception(inner_try_catch)),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const root)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == root->GetStatus()");
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Instantiated,
                Module::get_status(Local::<Module>::arrow(&raw const dep1)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == dep1->GetStatus()");
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const dep2)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == dep2->GetStatus()");
        }
        PersistentBase::<Module>::reset(DEP1_GLOBAL.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::reset(DEP2_GLOBAL.p() as *mut PersistentBase<Module>);
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_FAILURES2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_failures2_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_FAILURES2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleInstantiationFailures2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 290)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 290), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 290), UniquePtrModuleTestModuleInstantiationFailures2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleInstantiationFailures2Test>, UniquePtrModuleTestModuleInstantiationFailures2Test>(TestFactoryImpl::<ModuleTestModuleInstantiationFailures2Test>::new_module_test_module_instantiation_failures2_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleInstantiationFailures2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_INSTANTIATION_FAILURES2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationFailures2TestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleInstantiationFailures2Test),
    pub delete: unsafe fn(*mut ModuleTestModuleInstantiationFailures2Test),
    pub set_up: unsafe fn(*mut ModuleTestModuleInstantiationFailures2Test),
    pub tear_down: unsafe fn(*mut ModuleTestModuleInstantiationFailures2Test),
    pub test_body: unsafe fn(*mut ModuleTestModuleInstantiationFailures2Test),
    pub setup: unsafe fn(*mut ModuleTestModuleInstantiationFailures2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_INSTANTIATION_FAILURES2_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleInstantiationFailures2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleInstantiationFailures2TestVtable {
        destroy: ModuleTestModuleInstantiationFailures2Test::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleInstantiationFailures2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleInstantiationFailures2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn compile_specifier_as_module_resolve_callback(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    check_eq!(
        0,
        FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes)),
        c"0 == import_attributes->Length()"
    );
    let isolate = Isolate::get_current();
    let origin = module_origin(
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"module.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
        isolate,
    );
    rt::scoped!(
        ScriptCompilerSource,
        source = ScriptCompilerSource::with_origin(
            specifier,
            &raw const origin,
            std::ptr::null_mut::<CachedData>(),
            std::ptr::null_mut::<ConsumeCodeCacheTask>()
        )
    );
    MaybeLocal::from_local(MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
        isolate,
        &raw mut source,
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    )))
}

pub unsafe fn compile_specifier_as_module_resolve_callback_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
    compile_specifier_as_module_resolve_callback(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleEvaluationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let source_text = TestWithIsolate::new_string(
            this as *mut TestWithIsolate,
            c"import 'Object.expando = 5';import 'Object.expando *= 2';".as_ptr(),
        );
        let origin = module_origin(
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"file.js".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        let mut result = MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Evaluated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise = MaybeLocal::<Value>::to_local_checked(&raw mut result).as_promise();
        let _cmp = cmp_eq_impl_promise_state(
            Promise::state(Local::<Promise>::arrow(&raw const promise)),
            PromiseState::Fulfilled,
        );
        rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kFulfilled");
        check!(
            Value::is_undefined(Local::<Value>::arrow(&Promise::result(Local::<Promise>::arrow(&raw const promise)))),
            c"promise->Result()->IsUndefined()"
        );
        // TODO(v8:12781): One is_int32 matcher be added in
        // gmock-support.h, we could use is_int32 to replace
        // this.
        let res = TestWithIsolate::run_js(this as *mut TestWithIsolate, c"Object.expando".as_ptr());
        check!(Value::is_int32(Local::<Value>::arrow(&raw const res)), c"res->IsInt32()");
        check_eq!(
            10,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const res),
                TestWithContext::context(this as *const TestWithContext)
            )),
            c"10 == res->Int32Value(context()).FromJust()"
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ModuleEvaluation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                387,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                387,
            ),
            UniquePtrModuleTestModuleEvaluationTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ModuleTestModuleEvaluationTest>,
                    UniquePtrModuleTestModuleEvaluationTest,
                >(
                    TestFactoryImpl::<ModuleTestModuleEvaluationTest>::new_module_test_module_evaluation_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTestModuleEvaluationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_EVALUATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleEvaluationTest),
    pub delete: unsafe fn(*mut ModuleTestModuleEvaluationTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleEvaluationTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleEvaluationTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleEvaluationTest),
    pub setup: unsafe fn(*mut ModuleTestModuleEvaluationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_EVALUATION_TEST_VTABLE: rt::Const<(rt::VTable<ModuleTestModuleEvaluationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleTestModuleEvaluationTestVtable {
            destroy: ModuleTestModuleEvaluationTest::destroy,
            delete: |p0| unsafe {
                ModuleTestModuleEvaluationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ModuleTestModuleEvaluationTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationError1Test {
    pub base: TestWithContext,
}

impl ModuleTestModuleEvaluationError1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let source_text = TestWithIsolate::new_string(
            this as *mut TestWithIsolate,
            c"Object.x = (Object.x || 0) + 1; throw 'boom';".as_ptr(),
        );
        let origin = module_origin(
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"file.js".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            let mut result = MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Errored,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
            let exception = Module::get_exception(Local::<Module>::arrow(&raw const module));
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&raw const exception),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(v8:12781): One is_int32 matcher be added in
            // gmock-support.h, we could use is_int32 to replace
            // this.
            let res = TestWithIsolate::run_js(this as *mut TestWithIsolate, c"Object.x".as_ptr());
            check!(Value::is_int32(Local::<Value>::arrow(&raw const res)), c"res->IsInt32()");
            check_eq!(
                1,
                Maybe::<i32>::from_just_move(&mut Value::int32_value(
                    Local::<Value>::arrow(&raw const res),
                    TestWithContext::context(this as *const TestWithContext)
                )),
                c"1 == res->Int32Value(context()).FromJust()"
            );
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            check!(!TryCatch::has_caught(inner_try_catch), c"!inner_try_catch.HasCaught()");
            let promise = MaybeLocal::<Value>::to_local_checked(&raw mut result).as_promise();
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Rejected,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = cmp_eq_impl_value(
                &Promise::result(Local::<Promise>::arrow(&raw const promise)),
                &Module::get_exception(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"promise->Result() == module->GetException()");
        }
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            let mut result = MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Errored,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
            let exception = Module::get_exception(Local::<Module>::arrow(&raw const module));
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&raw const exception),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(v8:12781): One is_int32 matcher be added in
            // gmock-support.h, we could use is_int32 to replace
            // this.
            let res = TestWithIsolate::run_js(this as *mut TestWithIsolate, c"Object.x".as_ptr());
            check!(Value::is_int32(Local::<Value>::arrow(&raw const res)), c"res->IsInt32()");
            check_eq!(
                1,
                Maybe::<i32>::from_just_move(&mut Value::int32_value(
                    Local::<Value>::arrow(&raw const res),
                    TestWithContext::context(this as *const TestWithContext)
                )),
                c"1 == res->Int32Value(context()).FromJust()"
            );
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            check!(!TryCatch::has_caught(inner_try_catch), c"!inner_try_catch.HasCaught()");
            let promise = MaybeLocal::<Value>::to_local_checked(&raw mut result).as_promise();
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Rejected,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = cmp_eq_impl_value(
                &Promise::result(Local::<Promise>::arrow(&raw const promise)),
                &Module::get_exception(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"promise->Result() == module->GetException()");
        }
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_ERROR1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_error1_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_ERROR1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleEvaluationError1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 423)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 423), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 423), UniquePtrModuleTestModuleEvaluationError1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleEvaluationError1Test>, UniquePtrModuleTestModuleEvaluationError1Test>(TestFactoryImpl::<ModuleTestModuleEvaluationError1Test>::new_module_test_module_evaluation_error1_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleEvaluationError1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_EVALUATION_ERROR1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationError1TestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleEvaluationError1Test),
    pub delete: unsafe fn(*mut ModuleTestModuleEvaluationError1Test),
    pub set_up: unsafe fn(*mut ModuleTestModuleEvaluationError1Test),
    pub tear_down: unsafe fn(*mut ModuleTestModuleEvaluationError1Test),
    pub test_body: unsafe fn(*mut ModuleTestModuleEvaluationError1Test),
    pub setup: unsafe fn(*mut ModuleTestModuleEvaluationError1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_EVALUATION_ERROR1_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleEvaluationError1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleEvaluationError1TestVtable {
        destroy: ModuleTestModuleEvaluationError1Test::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleEvaluationError1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleEvaluationError1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static FAILURE_MODULE_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_failure_module_global() {
    rt::at_exit!(FAILURE_MODULE_GLOBAL.p());
}

pub static DEPENDENT_MODULE_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_dependent_module_global() {
    rt::at_exit!(DEPENDENT_MODULE_GLOBAL.p());
}

pub unsafe fn resolve_callback_for_module_evaluation_error2(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    check_eq!(
        0,
        FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes)),
        c"0 == import_attributes->Length()"
    );
    let isolate = Isolate::get_current();
    if Value::strict_equals(
        Local::<String>::arrow(&raw const specifier) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"./failure.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            FAILURE_MODULE_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else {
        check!(
            Value::strict_equals(
                Local::<String>::arrow(&raw const specifier) as *const Value,
                Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    c"./dependent.js".as_ptr(),
                    NewStringType::Normal,
                    -1
                )))
            ),
            c"specifier->StrictEquals( String::NewFromUtf8(isolate, \"./dependent.js\").ToLocalChecked())"
        );
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            DEPENDENT_MODULE_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    }
}

pub unsafe fn resolve_callback_for_module_evaluation_error2_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
    resolve_callback_for_module_evaluation_error2(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationError2Test {
    pub base: TestWithContext,
}

impl ModuleTestModuleEvaluationError2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let failure_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"throw 'boom';".as_ptr());
        let failure_origin = module_origin(
            Local::<Value>::from_local(TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"failure.js".as_ptr(),
            )),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            failure_source = ScriptCompilerSource::with_origin(
                failure_text,
                &raw const failure_origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let failure_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut failure_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        PersistentBase::<Module>::reset_with_isolate(
            FAILURE_MODULE_GLOBAL.p() as *mut PersistentBase<Module>,
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw const failure_module,
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const failure_module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == failure_module->GetStatus()");
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const failure_module),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_callback_for_module_evaluation_error2_plain),
                None
            )),
            c"failure_module ->InstantiateModule(context(), ResolveCallbackForModuleEvaluationError2) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const failure_module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == failure_module->GetStatus()");
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            let mut result = MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate(
                Local::<Module>::arrow(&raw const failure_module),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Errored,
                Module::get_status(Local::<Module>::arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == failure_module->GetStatus()");
            let exception = Module::get_exception(Local::<Module>::arrow(&raw const failure_module));
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&raw const exception),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            check!(!TryCatch::has_caught(inner_try_catch), c"!inner_try_catch.HasCaught()");
            let promise = MaybeLocal::<Value>::to_local_checked(&raw mut result).as_promise();
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Rejected,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = cmp_eq_impl_value(
                &Promise::result(Local::<Promise>::arrow(&raw const promise)),
                &Module::get_exception(Local::<Module>::arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, v8_fatal, c"promise->Result() == failure_module->GetException()");
        }
        let dependent_text = TestWithIsolate::new_string(
            this as *mut TestWithIsolate,
            c"import './failure.js'; export const c = 123;".as_ptr(),
        );
        let dependent_origin = module_origin(
            Local::<Value>::from_local(TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"dependent.js".as_ptr(),
            )),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            dependent_source = ScriptCompilerSource::with_origin(
                dependent_text,
                &raw const dependent_origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let dependent_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut dependent_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        PersistentBase::<Module>::reset_with_isolate(
            DEPENDENT_MODULE_GLOBAL.p() as *mut PersistentBase<Module>,
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw const dependent_module,
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const dependent_module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == dependent_module->GetStatus()");
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const dependent_module),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_callback_for_module_evaluation_error2_plain),
                None
            )),
            c"dependent_module ->InstantiateModule(context(), ResolveCallbackForModuleEvaluationError2) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const dependent_module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == dependent_module->GetStatus()");
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            let mut result = MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate(
                Local::<Module>::arrow(&raw const dependent_module),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Errored,
                Module::get_status(Local::<Module>::arrow(&raw const dependent_module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == dependent_module->GetStatus()");
            let exception = Module::get_exception(Local::<Module>::arrow(&raw const dependent_module));
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&raw const exception),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = cmp_eq_impl_value(
                &raw const exception,
                &Module::get_exception(Local::<Module>::arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, v8_fatal, c"exception == failure_module->GetException()");
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            check!(!TryCatch::has_caught(inner_try_catch), c"!inner_try_catch.HasCaught()");
            let promise = MaybeLocal::<Value>::to_local_checked(&raw mut result).as_promise();
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Rejected,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = cmp_eq_impl_value(
                &Promise::result(Local::<Promise>::arrow(&raw const promise)),
                &Module::get_exception(Local::<Module>::arrow(&raw const failure_module)),
            );
            rt::check!(_cmp, v8_fatal, c"promise->Result() == failure_module->GetException()");
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&Module::get_exception(Local::<Module>::arrow(&raw const failure_module))),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"failure_module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
        }
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        PersistentBase::<Module>::reset(FAILURE_MODULE_GLOBAL.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::reset(DEPENDENT_MODULE_GLOBAL.p() as *mut PersistentBase<Module>);
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_ERROR2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_error2_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_ERROR2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleEvaluationError2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 507)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 507), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 507), UniquePtrModuleTestModuleEvaluationError2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleEvaluationError2Test>, UniquePtrModuleTestModuleEvaluationError2Test>(TestFactoryImpl::<ModuleTestModuleEvaluationError2Test>::new_module_test_module_evaluation_error2_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleEvaluationError2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_EVALUATION_ERROR2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationError2TestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleEvaluationError2Test),
    pub delete: unsafe fn(*mut ModuleTestModuleEvaluationError2Test),
    pub set_up: unsafe fn(*mut ModuleTestModuleEvaluationError2Test),
    pub tear_down: unsafe fn(*mut ModuleTestModuleEvaluationError2Test),
    pub test_body: unsafe fn(*mut ModuleTestModuleEvaluationError2Test),
    pub setup: unsafe fn(*mut ModuleTestModuleEvaluationError2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_EVALUATION_ERROR2_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleEvaluationError2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleEvaluationError2TestVtable {
        destroy: ModuleTestModuleEvaluationError2Test::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleEvaluationError2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleEvaluationError2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationCompletion1Test {
    pub base: TestWithContext,
}

impl ModuleTestModuleEvaluationCompletion1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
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
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, src);
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                )),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Instantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
            // Evaluate twice.
            let result_1 =
                Local::<Value>::from_local_promise(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                )));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Evaluated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
            let result_2 =
                Local::<Value>::from_local_promise(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                )));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Evaluated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
            let promise = result_1.as_promise();
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Fulfilled,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kFulfilled");
            check!(
                Value::is_undefined(Local::<Value>::arrow(&Promise::result(Local::<Promise>::arrow(
                    &raw const promise
                )))),
                c"promise->Result()->IsUndefined()"
            );
            // Second evaluation should return the same promise.
            let promise_too = result_2.as_promise();
            let _cmp = cmp_eq_impl_local_2::<Promise, Promise>(&raw const promise, &raw const promise_too);
            rt::check!(_cmp, v8_fatal, c"promise == promise_too");
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise_too)),
                PromiseState::Fulfilled,
            );
            rt::check!(_cmp, v8_fatal, c"promise_too->State() == v8::Promise::kFulfilled");
            check!(
                Value::is_undefined(Local::<Value>::arrow(&Promise::result(Local::<Promise>::arrow(
                    &raw const promise_too
                )))),
                c"promise_too->Result()->IsUndefined()"
            );
        }
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_COMPLETION1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_completion1_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_COMPLETION1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleEvaluationCompletion1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 580)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 580), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 580), UniquePtrModuleTestModuleEvaluationCompletion1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleEvaluationCompletion1Test>, UniquePtrModuleTestModuleEvaluationCompletion1Test>(TestFactoryImpl::<ModuleTestModuleEvaluationCompletion1Test>::new_module_test_module_evaluation_completion1_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleEvaluationCompletion1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_EVALUATION_COMPLETION1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationCompletion1TestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleEvaluationCompletion1Test),
    pub delete: unsafe fn(*mut ModuleTestModuleEvaluationCompletion1Test),
    pub set_up: unsafe fn(*mut ModuleTestModuleEvaluationCompletion1Test),
    pub tear_down: unsafe fn(*mut ModuleTestModuleEvaluationCompletion1Test),
    pub test_body: unsafe fn(*mut ModuleTestModuleEvaluationCompletion1Test),
    pub setup: unsafe fn(*mut ModuleTestModuleEvaluationCompletion1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_EVALUATION_COMPLETION1_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleEvaluationCompletion1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleEvaluationCompletion1TestVtable {
        destroy: ModuleTestModuleEvaluationCompletion1Test::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleEvaluationCompletion1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleEvaluationCompletion1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationCompletion2Test {
    pub base: TestWithContext,
}

impl ModuleTestModuleEvaluationCompletion2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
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
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, src);
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                )),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Instantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
            let result_1 =
                Local::<Value>::from_local_promise(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                )));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Evaluated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
            let result_2 =
                Local::<Value>::from_local_promise(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                )));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Evaluated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
            let promise = result_1.as_promise();
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Fulfilled,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kFulfilled");
            check!(
                Value::is_undefined(Local::<Value>::arrow(&Promise::result(Local::<Promise>::arrow(
                    &raw const promise
                )))),
                c"promise->Result()->IsUndefined()"
            );
            // Second Evaluation should return the same promise.
            let promise_too = result_2.as_promise();
            let _cmp = cmp_eq_impl_local_2::<Promise, Promise>(&raw const promise, &raw const promise_too);
            rt::check!(_cmp, v8_fatal, c"promise == promise_too");
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise_too)),
                PromiseState::Fulfilled,
            );
            rt::check!(_cmp, v8_fatal, c"promise_too->State() == v8::Promise::kFulfilled");
            check!(
                Value::is_undefined(Local::<Value>::arrow(&Promise::result(Local::<Promise>::arrow(
                    &raw const promise_too
                )))),
                c"promise_too->Result()->IsUndefined()"
            );
        }
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_COMPLETION2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_completion2_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_COMPLETION2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleEvaluationCompletion2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 636)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 636), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 636), UniquePtrModuleTestModuleEvaluationCompletion2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleEvaluationCompletion2Test>, UniquePtrModuleTestModuleEvaluationCompletion2Test>(TestFactoryImpl::<ModuleTestModuleEvaluationCompletion2Test>::new_module_test_module_evaluation_completion2_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleEvaluationCompletion2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_EVALUATION_COMPLETION2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationCompletion2TestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleEvaluationCompletion2Test),
    pub delete: unsafe fn(*mut ModuleTestModuleEvaluationCompletion2Test),
    pub set_up: unsafe fn(*mut ModuleTestModuleEvaluationCompletion2Test),
    pub tear_down: unsafe fn(*mut ModuleTestModuleEvaluationCompletion2Test),
    pub test_body: unsafe fn(*mut ModuleTestModuleEvaluationCompletion2Test),
    pub setup: unsafe fn(*mut ModuleTestModuleEvaluationCompletion2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_EVALUATION_COMPLETION2_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleEvaluationCompletion2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleEvaluationCompletion2TestVtable {
        destroy: ModuleTestModuleEvaluationCompletion2Test::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleEvaluationCompletion2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleEvaluationCompletion2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleNamespaceTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleNamespaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let reference_error = MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(
            Local::<Value>::arrow(&TestWithIsolate::run_js(this as *mut TestWithIsolate, c"ReferenceError".as_ptr())),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"import {a, b} from 'export var a = 1; export let b = 2';export function geta() {return a};export function getb() {return b};export let radio = 3;export var gaga = 4;".as_ptr());
        let origin = module_origin(
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"file.js".as_ptr())),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        let ns = Module::get_module_namespace(Local::<Module>::arrow(&raw const module), ModuleImportPhase::Evaluation);
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        let nsobj = MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(
            Local::<Value>::arrow(&raw const ns),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_local::<Context, Context>(
            &MaybeLocal::<Context>::to_local_checked(&mut Object::get_creation_context_with_isolate(
                Local::<Object>::arrow(&raw const nsobj),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            )),
            &TestWithContext::context(this as *const TestWithContext),
        );
        rt::check!(_cmp, v8_fatal, c"nsobj->GetCreationContext(isolate()).ToLocalChecked() == context()");
        // a, b
        check!(
            Value::is_undefined(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&raw const nsobj),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"a".as_ptr()))
            )))),
            c"nsobj->Get(context(), NewString(\"a\")).ToLocalChecked()->IsUndefined()"
        );
        check!(
            Value::is_undefined(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&raw const nsobj),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"b".as_ptr()))
            )))),
            c"nsobj->Get(context(), NewString(\"b\")).ToLocalChecked()->IsUndefined()"
        );
        // geta
        let geta = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"geta".as_ptr())),
        ));
        let a = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&geta.as_function()),
            TestWithContext::context(this as *const TestWithContext),
            geta,
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        check!(Value::is_undefined(Local::<Value>::arrow(&raw const a)), c"a->IsUndefined()");
        // getb
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            let getb = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&raw const nsobj),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"getb".as_ptr())),
            ));
            check!(
                Function::call(
                    Local::<Function>::arrow(&getb.as_function()),
                    TestWithContext::context(this as *const TestWithContext),
                    getb,
                    0,
                    std::ptr::null_mut::<Local<Value>>()
                )
                .is_empty(),
                c"getb.As<v8::Function>()->Call(context(), getb, 0, nullptr).IsEmpty()"
            );
            check!(TryCatch::has_caught(inner_try_catch), c"inner_try_catch.HasCaught()");
            check!(
                Maybe::<bool>::from_just_move(&mut Value::instance_of(
                    Local::<Value>::arrow(&TryCatch::exception(inner_try_catch)),
                    TestWithContext::context(this as *const TestWithContext),
                    reference_error
                )),
                c"inner_try_catch.Exception() ->InstanceOf(context(), ReferenceError) .FromJust()"
            );
        }
        // radio
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            check!(
                Object::get(
                    Local::<Object>::arrow(&raw const nsobj),
                    TestWithContext::context(this as *const TestWithContext),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"radio".as_ptr()
                    ))
                )
                .is_empty(),
                c"nsobj->Get(context(), NewString(\"radio\")).IsEmpty()"
            );
            check!(TryCatch::has_caught(inner_try_catch), c"inner_try_catch.HasCaught()");
            check!(
                Maybe::<bool>::from_just_move(&mut Value::instance_of(
                    Local::<Value>::arrow(&TryCatch::exception(inner_try_catch)),
                    TestWithContext::context(this as *const TestWithContext),
                    reference_error
                )),
                c"inner_try_catch.Exception() ->InstanceOf(context(), ReferenceError) .FromJust()"
            );
        }
        // gaga
        let gaga = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"gaga".as_ptr())),
        ));
        check!(Value::is_undefined(Local::<Value>::arrow(&raw const gaga)), c"gaga->IsUndefined()");
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Evaluated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
        // geta
        let geta = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"geta".as_ptr())),
        ));
        let a = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&geta.as_function()),
            TestWithContext::context(this as *const TestWithContext),
            geta,
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        check_eq!(
            1,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const a),
                TestWithContext::context(this as *const TestWithContext)
            )),
            c"1 == a->Int32Value(context()).FromJust()"
        );
        // getb
        let getb = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"getb".as_ptr())),
        ));
        let b = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&getb.as_function()),
            TestWithContext::context(this as *const TestWithContext),
            getb,
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        check_eq!(
            2,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const b),
                TestWithContext::context(this as *const TestWithContext)
            )),
            c"2 == b->Int32Value(context()).FromJust()"
        );
        // radio
        let radio = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"radio".as_ptr())),
        ));
        check_eq!(
            3,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const radio),
                TestWithContext::context(this as *const TestWithContext)
            )),
            c"3 == radio->Int32Value(context()).FromJust()"
        );
        // gaga
        let gaga = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const nsobj),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"gaga".as_ptr())),
        ));
        check_eq!(
            4,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const gaga),
                TestWithContext::context(this as *const TestWithContext)
            )),
            c"4 == gaga->Int32Value(context()).FromJust()"
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_NAMESPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_namespace_test_test_info() {
    *MODULE_TEST_MODULE_NAMESPACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ModuleNamespace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                690,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                690,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                690,
            ),
            UniquePtrModuleTestModuleNamespaceTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ModuleTestModuleNamespaceTest>,
                    UniquePtrModuleTestModuleNamespaceTest,
                >(
                    TestFactoryImpl::<ModuleTestModuleNamespaceTest>::new_module_test_module_namespace_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTestModuleNamespaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_NAMESPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleNamespaceTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleNamespaceTest),
    pub delete: unsafe fn(*mut ModuleTestModuleNamespaceTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleNamespaceTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleNamespaceTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleNamespaceTest),
    pub setup: unsafe fn(*mut ModuleTestModuleNamespaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_NAMESPACE_TEST_VTABLE: rt::Const<(rt::VTable<ModuleTestModuleNamespaceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleTestModuleNamespaceTestVtable {
            destroy: ModuleTestModuleNamespaceTest::destroy,
            delete: |p0| unsafe {
                ModuleTestModuleNamespaceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ModuleTestModuleNamespaceTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTopLevelAwaitTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleEvaluationTopLevelAwaitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let sources: [*const i8; 3] =
            [c"await 42".as_ptr(), c"import 'await 42';".as_ptr(), c"import '42'; import 'await 42';".as_ptr()];
        for src in rt::values_in(&raw const sources) {
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, src);
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                )),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Instantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise = Local::<Promise>::cast_2(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Evaluated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Fulfilled,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kFulfilled");
            check!(
                Value::is_undefined(Local::<Value>::arrow(&Promise::result(Local::<Promise>::arrow(
                    &raw const promise
                )))),
                c"promise->Result()->IsUndefined()"
            );
            check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        }
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_top_level_await_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleEvaluationTopLevelAwait".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 795)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 795), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 795), UniquePtrModuleTestModuleEvaluationTopLevelAwaitTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleEvaluationTopLevelAwaitTest>, UniquePtrModuleTestModuleEvaluationTopLevelAwaitTest>(TestFactoryImpl::<ModuleTestModuleEvaluationTopLevelAwaitTest>::new_module_test_module_evaluation_top_level_await_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleEvaluationTopLevelAwaitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTopLevelAwaitTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitTest),
    pub delete: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitTest),
    pub setup: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleEvaluationTopLevelAwaitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleEvaluationTopLevelAwaitTestVtable {
        destroy: ModuleTestModuleEvaluationTopLevelAwaitTest::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleEvaluationTopLevelAwaitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleEvaluationTopLevelAwaitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTopLevelAwaitErrorTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleEvaluationTopLevelAwaitErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let sources: [*const i8; 3] = [
            c"await 42; throw 'boom';".as_ptr(),
            c"import 'await 42; throw \"boom\";';".as_ptr(),
            c"import '42'; import 'await 42; throw \"boom\";';".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, src);
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                )),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Instantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise = Local::<Promise>::cast_2(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Errored,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Rejected,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&Promise::result(Local::<Promise>::arrow(&raw const promise))),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"promise->Result()->StrictEquals(NewString(\"boom\"))"
            );
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&Module::get_exception(Local::<Module>::arrow(&raw const module))),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(cbruni) I am not sure, but this might not be supposed to throw
            // because it is async.
            check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        }
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_top_level_await_error_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleEvaluationTopLevelAwaitError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 825)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 825), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 825), UniquePtrModuleTestModuleEvaluationTopLevelAwaitErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleEvaluationTopLevelAwaitErrorTest>, UniquePtrModuleTestModuleEvaluationTopLevelAwaitErrorTest>(TestFactoryImpl::<ModuleTestModuleEvaluationTopLevelAwaitErrorTest>::new_module_test_module_evaluation_top_level_await_error_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleEvaluationTopLevelAwaitErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTopLevelAwaitErrorTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitErrorTest),
    pub delete: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitErrorTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitErrorTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitErrorTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitErrorTest),
    pub setup: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleEvaluationTopLevelAwaitErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleEvaluationTopLevelAwaitErrorTestVtable {
        destroy: ModuleTestModuleEvaluationTopLevelAwaitErrorTest::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleEvaluationTopLevelAwaitErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleEvaluationTopLevelAwaitErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicImportData {
    pub isolate: *mut Isolate,
    pub resolver: Global<PromiseResolver>,
    pub context: Global<Context>,
    pub should_resolve: bool,
}

impl DynamicImportData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Global::<Context>::destroy(&raw mut (*this).context);
        Global::<PromiseResolver>::destroy(&raw mut (*this).resolver);
    }
}

rt::forward!(DynamicImportData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl DynamicImportData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate_: *mut Isolate,
        resolver_: Local<PromiseResolver>,
        context_: Local<Context>,
        should_resolve_: bool,
    ) {
        (*this).isolate = isolate_;
        (*this).resolver = Global::<PromiseResolver>::new();
        (*this).context = Global::<Context>::new();
        (*this).should_resolve = should_resolve_;
        PersistentBase::<PromiseResolver>::reset_with_isolate(
            &raw mut (*this).resolver.base,
            (*this).isolate,
            &raw const resolver_,
        );
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            (*this).isolate,
            &raw const context_,
        );
    }
}

pub unsafe fn do_host_import_module_dynamically(data: Local<Data>) {
    rt::scoped!(unique_ptr<DynamicImportData, default_delete<DynamicImportData>>, import_data_ = unique_ptr::<DynamicImportData, default_delete<DynamicImportData>>::with_p(External::value(Local::<External>::arrow(&data.as_external()), EXTERNAL_POINTER_TYPE_TAG_DEFAULT) as *mut DynamicImportData));
    let isolate = (*import_data_.arrow()).isolate;
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let resolver = PersistentBase::<PromiseResolver>::get(&raw const (*import_data_.arrow()).resolver.base, isolate);
    let realm = PersistentBase::<Context>::get(&raw const (*import_data_.arrow()).context.base, isolate);
    rt::object!(context_scope = ContextScope::construct(realm));
    if (*import_data_.arrow()).should_resolve {
        Maybe::<bool>::to_checked(&PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            realm,
            Local::<Value>::from_local_boolean(true_(isolate)),
        ));
    } else {
        Maybe::<bool>::to_checked(&PromiseResolver::reject(
            Local::<PromiseResolver>::arrow(&raw const resolver),
            realm,
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                c"boom".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
        ));
    }
}

pub unsafe fn do_host_import_module_dynamically_plain(p0: usize) {
    do_host_import_module_dynamically(rt::same_bytes(p0))
}

pub unsafe fn host_import_module_dynamically_callback_resolve(
    context: Local<Context>,
    host_defined_options: Local<Data>,
    resource_name: Local<Value>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
) -> MaybeLocal<Promise> {
    let isolate = Isolate::get_current();
    let resolver = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(context));
    let data = rt::operator_new(size_of::<DynamicImportData>()) as *mut DynamicImportData;
    DynamicImportData::construct(data, isolate, resolver, context, true);
    MicrotaskQueue::enqueue_microtask_isolate_fn_data(
        Context::get_microtask_queue(Local::<Context>::arrow(&raw const context)) as *mut MicrotaskQueue,
        isolate,
        Some(do_host_import_module_dynamically_plain),
        Local::<Data>::from_local_external(External::make(
            isolate,
            data as *mut rt::c_void,
            EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
        )),
    );
    MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver)))
}

pub unsafe fn host_import_module_dynamically_callback_resolve_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> MaybeLocal<Promise> {
    host_import_module_dynamically_callback_resolve(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

pub unsafe fn host_import_module_dynamically_callback_reject(
    context: Local<Context>,
    host_defined_options: Local<Data>,
    resource_name: Local<Value>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
) -> MaybeLocal<Promise> {
    let isolate = Isolate::get_current();
    let resolver = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(context));
    let data = rt::operator_new(size_of::<DynamicImportData>()) as *mut DynamicImportData;
    DynamicImportData::construct(data, isolate, resolver, context, false);
    MicrotaskQueue::enqueue_microtask_isolate_fn_data(
        Context::get_microtask_queue(Local::<Context>::arrow(&raw const context)) as *mut MicrotaskQueue,
        isolate,
        Some(do_host_import_module_dynamically_plain),
        Local::<Data>::from_local_external(External::make(
            isolate,
            data as *mut rt::c_void,
            EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
        )),
    );
    MaybeLocal::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver)))
}

pub unsafe fn host_import_module_dynamically_callback_reject_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> MaybeLocal<Promise> {
    host_import_module_dynamically_callback_reject(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        Isolate::set_microtasks_policy(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            MicrotasksPolicy::Explicit,
        );
        Isolate::set_host_import_module_dynamically_callback(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(host_import_module_dynamically_callback_resolve_plain),
        );
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let sources: [*const i8; 3] = [
            c"await import('foo');".as_ptr(),
            c"import 'await import(\"foo\");';".as_ptr(),
            c"import '42'; import 'await import(\"foo\");';".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, src);
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                )),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Instantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise = Local::<Promise>::cast_2(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Evaluated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Pending,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kPending");
            check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
            Isolate::perform_microtask_checkpoint(TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Fulfilled,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kFulfilled");
        }
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_top_level_await_dynamic_import_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleEvaluationTopLevelAwaitDynamicImport".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 926)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 926), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 926), UniquePtrModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest>, UniquePtrModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest>(TestFactoryImpl::<ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest>::new_module_test_module_evaluation_top_level_await_dynamic_import_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest),
    pub delete: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest),
    pub setup:
        unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTestVtable {
        destroy: ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        Isolate::set_microtasks_policy(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            MicrotasksPolicy::Explicit,
        );
        Isolate::set_host_import_module_dynamically_callback(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(host_import_module_dynamically_callback_reject_plain),
        );
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let sources: [*const i8; 3] = [
            c"await import('foo');".as_ptr(),
            c"import 'await import(\"foo\");';".as_ptr(),
            c"import '42'; import 'await import(\"foo\");';".as_ptr(),
        ];
        for src in rt::values_in(&raw const sources) {
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, src);
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                )),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Instantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
            let promise = Local::<Promise>::cast_2(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            )));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Evaluated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Pending,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kPending");
            check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
            Isolate::perform_microtask_checkpoint(TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Errored,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
            let _cmp = cmp_eq_impl_promise_state(
                Promise::state(Local::<Promise>::arrow(&raw const promise)),
                PromiseState::Rejected,
            );
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&Promise::result(Local::<Promise>::arrow(&raw const promise))),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"promise->Result()->StrictEquals(NewString(\"boom\"))"
            );
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&Module::get_exception(Local::<Module>::arrow(&raw const module))),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"boom".as_ptr()
                    ))
                ),
                c"module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
            check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        }
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_top_level_await_dynamic_import_error_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ModuleEvaluationTopLevelAwaitDynamicImportError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                962,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                962,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                962,
            ),
            UniquePtrModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest>,
                        UniquePtrModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest,
                    >(TestFactoryImpl::<
                        ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest,
                    >::new_module_test_module_evaluation_top_level_await_dynamic_import_error_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest),
    pub delete: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest),
    pub setup: unsafe fn(
        *mut ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTestVtable {
        destroy: ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestTerminateExecutionTopLevelAwaitSyncTest {
    pub base: TestWithContext,
}

impl ModuleTestTerminateExecutionTopLevelAwaitSyncTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"terminate".as_ptr(),
            )),
            Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(&mut Function::make(
                TestWithContext::context(this as *const TestWithContext),
                Some(|info: *const FunctionCallbackInfo<Value>| {
                    Isolate::terminate_execution(FunctionCallbackInfo::<Value>::get_isolate(info));
                }),
                Local::<Data>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ))),
        ));
        let source_text =
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"terminate(); while (true) {}".as_ptr());
        let origin = module_origin(
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"file.js".as_ptr())),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        check!(
            Module::evaluate(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext)
            )
            .is_empty(),
            c"module->Evaluate(context()).IsEmpty()"
        );
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
        let _cmp = cmp_eq_impl_module_status(
            Module::get_status(Local::<Module>::arrow(&raw const module)),
            ModuleStatus::Errored,
        );
        rt::check!(_cmp, v8_fatal, c"module->GetStatus() == Module::kErrored");
        let _cmp = cmp_eq_impl_local_2::<Value, Primitive>(
            &Module::get_exception(Local::<Module>::arrow(&raw const module)),
            &null(TestWithIsolate::isolate(this as *const TestWithIsolate)),
        );
        rt::check!(_cmp, v8_fatal, c"module->GetException() == v8::Null(isolate())");
    }
}

pub static MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_SYNC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_terminate_execution_top_level_await_sync_test_test_info() {
    *MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_SYNC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TerminateExecutionTopLevelAwaitSync".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1002)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1002), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1002), UniquePtrModuleTestTerminateExecutionTopLevelAwaitSyncTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestTerminateExecutionTopLevelAwaitSyncTest>, UniquePtrModuleTestTerminateExecutionTopLevelAwaitSyncTest>(TestFactoryImpl::<ModuleTestTerminateExecutionTopLevelAwaitSyncTest>::new_module_test_terminate_execution_top_level_await_sync_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestTerminateExecutionTopLevelAwaitSyncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_SYNC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestTerminateExecutionTopLevelAwaitSyncTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitSyncTest),
    pub delete: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitSyncTest),
    pub set_up: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitSyncTest),
    pub tear_down: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitSyncTest),
    pub test_body: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitSyncTest),
    pub setup: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitSyncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_SYNC_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestTerminateExecutionTopLevelAwaitSyncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestTerminateExecutionTopLevelAwaitSyncTestVtable {
        destroy: ModuleTestTerminateExecutionTopLevelAwaitSyncTest::destroy,
        delete: |p0| unsafe {
            ModuleTestTerminateExecutionTopLevelAwaitSyncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestTerminateExecutionTopLevelAwaitSyncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestTerminateExecutionTopLevelAwaitAsyncTest {
    pub base: TestWithContext,
}

impl ModuleTestTerminateExecutionTopLevelAwaitAsyncTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"terminate".as_ptr(),
            )),
            Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(&mut Function::make(
                TestWithContext::context(this as *const TestWithContext),
                Some(|info: *const FunctionCallbackInfo<Value>| {
                    Isolate::terminate_execution(FunctionCallbackInfo::<Value>::get_isolate(info));
                }),
                Local::<Data>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ))),
        ));
        let eval_promise = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(
            TestWithContext::context(this as *const TestWithContext),
        ));
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"evalPromise".as_ptr(),
            )),
            Local::<Value>::from_local_promise_resolver(eval_promise),
        ));
        let source_text = TestWithIsolate::new_string(
            this as *mut TestWithIsolate,
            c"await evalPromise; terminate(); while (true) {}".as_ptr(),
        );
        let origin = module_origin(
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"file.js".as_ptr())),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let promise = Local::<Promise>::cast_2(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        )));
        let _cmp = cmp_eq_impl_module_status(
            Module::get_status(Local::<Module>::arrow(&raw const module)),
            ModuleStatus::Evaluated,
        );
        rt::check!(_cmp, v8_fatal, c"module->GetStatus() == Module::kEvaluated");
        let _cmp = cmp_eq_impl_promise_state(
            Promise::state(Local::<Promise>::arrow(&raw const promise)),
            PromiseState::Pending,
        );
        rt::check!(_cmp, v8_fatal, c"promise->State() == Promise::PromiseState::kPending");
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(!TryCatch::has_terminated(try_catch), c"!try_catch.HasTerminated()");
        Maybe::<bool>::to_checked(&PromiseResolver::resolve(
            Local::<PromiseResolver>::arrow(&raw const eval_promise),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local_primitive(undefined(TestWithIsolate::isolate(this as *const TestWithIsolate))),
        ));
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
        let _cmp = cmp_eq_impl_promise_state(
            Promise::state(Local::<Promise>::arrow(&raw const promise)),
            PromiseState::Pending,
        );
        rt::check!(_cmp, v8_fatal, c"promise->State() == Promise::PromiseState::kPending");
        // The termination exception doesn't trigger the module's
        // catch handler, so the module isn't transitioned to Errored.
        let _cmp = cmp_eq_impl_module_status(
            Module::get_status(Local::<Module>::arrow(&raw const module)),
            ModuleStatus::Evaluated,
        );
        rt::check!(_cmp, v8_fatal, c"module->GetStatus() == Module::kEvaluated");
    }
}

pub static MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_ASYNC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_terminate_execution_top_level_await_async_test_test_info() {
    *MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_ASYNC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TerminateExecutionTopLevelAwaitAsync".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1033)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1033), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1033), UniquePtrModuleTestTerminateExecutionTopLevelAwaitAsyncTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestTerminateExecutionTopLevelAwaitAsyncTest>, UniquePtrModuleTestTerminateExecutionTopLevelAwaitAsyncTest>(TestFactoryImpl::<ModuleTestTerminateExecutionTopLevelAwaitAsyncTest>::new_module_test_terminate_execution_top_level_await_async_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestTerminateExecutionTopLevelAwaitAsyncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_ASYNC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestTerminateExecutionTopLevelAwaitAsyncTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitAsyncTest),
    pub delete: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitAsyncTest),
    pub set_up: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitAsyncTest),
    pub tear_down: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitAsyncTest),
    pub test_body: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitAsyncTest),
    pub setup: unsafe fn(*mut ModuleTestTerminateExecutionTopLevelAwaitAsyncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_ASYNC_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestTerminateExecutionTopLevelAwaitAsyncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestTerminateExecutionTopLevelAwaitAsyncTestVtable {
        destroy: ModuleTestTerminateExecutionTopLevelAwaitAsyncTest::destroy,
        delete: |p0| unsafe {
            ModuleTestTerminateExecutionTopLevelAwaitAsyncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestTerminateExecutionTopLevelAwaitAsyncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static ASYNC_LEAF_MODULE_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_async_leaf_module_global() {
    rt::at_exit!(ASYNC_LEAF_MODULE_GLOBAL.p());
}

pub static SYNC_LEAF_MODULE_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_sync_leaf_module_global() {
    rt::at_exit!(SYNC_LEAF_MODULE_GLOBAL.p());
}

pub static CYCLE_SELF_MODULE_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_cycle_self_module_global() {
    rt::at_exit!(CYCLE_SELF_MODULE_GLOBAL.p());
}

pub static CYCLE_ONE_MODULE_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_cycle_one_module_global() {
    rt::at_exit!(CYCLE_ONE_MODULE_GLOBAL.p());
}

pub static CYCLE_TWO_MODULE_GLOBAL: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_cycle_two_module_global() {
    rt::at_exit!(CYCLE_TWO_MODULE_GLOBAL.p());
}

pub unsafe fn resolve_callback_for_is_graph_async_top_level_await(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    check_eq!(
        0,
        FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes)),
        c"0 == import_attributes->Length()"
    );
    let isolate = Isolate::get_current();
    if Value::strict_equals(
        Local::<String>::arrow(&raw const specifier) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"./async_leaf.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            ASYNC_LEAF_MODULE_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::strict_equals(
        Local::<String>::arrow(&raw const specifier) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"./sync_leaf.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            SYNC_LEAF_MODULE_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::strict_equals(
        Local::<String>::arrow(&raw const specifier) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"./cycle_self.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            CYCLE_SELF_MODULE_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else if Value::strict_equals(
        Local::<String>::arrow(&raw const specifier) as *const Value,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"./cycle_one.js".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    ) {
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            CYCLE_ONE_MODULE_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    } else {
        check!(
            Value::strict_equals(
                Local::<String>::arrow(&raw const specifier) as *const Value,
                Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    c"./cycle_two.js".as_ptr(),
                    NewStringType::Normal,
                    -1
                )))
            ),
            c"specifier->StrictEquals( String::NewFromUtf8(isolate, \"./cycle_two.js\").ToLocalChecked())"
        );
        MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
            CYCLE_TWO_MODULE_GLOBAL.p() as *const PersistentBase<Module>,
            isolate,
        ))
    }
}

pub unsafe fn resolve_callback_for_is_graph_async_top_level_await_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
    resolve_callback_for_is_graph_async_top_level_await(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestIsGraphAsyncTopLevelAwaitTest {
    pub base: TestWithContext,
}

impl ModuleTestIsGraphAsyncTopLevelAwaitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"await notExecuted();".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"async_leaf.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let async_leaf_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                ASYNC_LEAF_MODULE_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const async_leaf_module,
            );
            check!(Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(Local::<Module>::arrow(&raw const async_leaf_module), TestWithContext::context(this as *const TestWithContext), Some(resolve_callback_for_is_graph_async_top_level_await_plain), None)), c"async_leaf_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            check!(
                Module::is_graph_async(Local::<Module>::arrow(&raw const async_leaf_module)),
                c"async_leaf_module->IsGraphAsync()"
            );
        }
        {
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"notExecuted();".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"sync_leaf.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let sync_leaf_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                SYNC_LEAF_MODULE_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const sync_leaf_module,
            );
            check!(Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(Local::<Module>::arrow(&raw const sync_leaf_module), TestWithContext::context(this as *const TestWithContext), Some(resolve_callback_for_is_graph_async_top_level_await_plain), None)), c"sync_leaf_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            check!(
                !Module::is_graph_async(Local::<Module>::arrow(&raw const sync_leaf_module)),
                c"!sync_leaf_module->IsGraphAsync()"
            );
        }
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"import './async_leaf.js'".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"import_async.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(resolve_callback_for_is_graph_async_top_level_await_plain),
                    None
                )),
                c"module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()"
            );
            check!(Module::is_graph_async(Local::<Module>::arrow(&raw const module)), c"module->IsGraphAsync()");
        }
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"import './sync_leaf.js'".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"import_sync.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(resolve_callback_for_is_graph_async_top_level_await_plain),
                    None
                )),
                c"module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()"
            );
            check!(!Module::is_graph_async(Local::<Module>::arrow(&raw const module)), c"!module->IsGraphAsync()");
        }
        {
            let source_text = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import './cycle_self.js'\nimport './async_leaf.js'".as_ptr(),
            );
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"cycle_self.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let cycle_self_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                CYCLE_SELF_MODULE_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const cycle_self_module,
            );
            check!(Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(Local::<Module>::arrow(&raw const cycle_self_module), TestWithContext::context(this as *const TestWithContext), Some(resolve_callback_for_is_graph_async_top_level_await_plain), None)), c"cycle_self_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            check!(
                Module::is_graph_async(Local::<Module>::arrow(&raw const cycle_self_module)),
                c"cycle_self_module->IsGraphAsync()"
            );
        }
        {
            let source_text1 =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"import './cycle_two.js'".as_ptr());
            let origin1 = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"cycle_one.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source1 = ScriptCompilerSource::with_origin(
                    source_text1,
                    &raw const origin1,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let cycle_one_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source1,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                CYCLE_ONE_MODULE_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const cycle_one_module,
            );
            let source_text2 = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import './cycle_one.js'\nimport './async_leaf.js'".as_ptr(),
            );
            let origin2 = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"cycle_two.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source2 = ScriptCompilerSource::with_origin(
                    source_text2,
                    &raw const origin2,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let cycle_two_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source2,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Module>::reset_with_isolate(
                CYCLE_TWO_MODULE_GLOBAL.p() as *mut PersistentBase<Module>,
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw const cycle_two_module,
            );
            check!(Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(Local::<Module>::arrow(&raw const cycle_one_module), TestWithContext::context(this as *const TestWithContext), Some(resolve_callback_for_is_graph_async_top_level_await_plain), None)), c"cycle_one_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            check!(
                Module::is_graph_async(Local::<Module>::arrow(&raw const cycle_one_module)),
                c"cycle_one_module->IsGraphAsync()"
            );
            check!(
                Module::is_graph_async(Local::<Module>::arrow(&raw const cycle_two_module)),
                c"cycle_two_module->IsGraphAsync()"
            );
        }
        PersistentBase::<Module>::reset(ASYNC_LEAF_MODULE_GLOBAL.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::reset(SYNC_LEAF_MODULE_GLOBAL.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::reset(CYCLE_SELF_MODULE_GLOBAL.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::reset(CYCLE_ONE_MODULE_GLOBAL.p() as *mut PersistentBase<Module>);
        PersistentBase::<Module>::reset(CYCLE_TWO_MODULE_GLOBAL.p() as *mut PersistentBase<Module>);
    }
}

pub static MODULE_TEST_IS_GRAPH_ASYNC_TOP_LEVEL_AWAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_is_graph_async_top_level_await_test_test_info() {
    *MODULE_TEST_IS_GRAPH_ASYNC_TOP_LEVEL_AWAIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IsGraphAsyncTopLevelAwait".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1115)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1115), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1115), UniquePtrModuleTestIsGraphAsyncTopLevelAwaitTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestIsGraphAsyncTopLevelAwaitTest>, UniquePtrModuleTestIsGraphAsyncTopLevelAwaitTest>(TestFactoryImpl::<ModuleTestIsGraphAsyncTopLevelAwaitTest>::new_module_test_is_graph_async_top_level_await_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestIsGraphAsyncTopLevelAwaitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_IS_GRAPH_ASYNC_TOP_LEVEL_AWAIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestIsGraphAsyncTopLevelAwaitTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestIsGraphAsyncTopLevelAwaitTest),
    pub delete: unsafe fn(*mut ModuleTestIsGraphAsyncTopLevelAwaitTest),
    pub set_up: unsafe fn(*mut ModuleTestIsGraphAsyncTopLevelAwaitTest),
    pub tear_down: unsafe fn(*mut ModuleTestIsGraphAsyncTopLevelAwaitTest),
    pub test_body: unsafe fn(*mut ModuleTestIsGraphAsyncTopLevelAwaitTest),
    pub setup: unsafe fn(*mut ModuleTestIsGraphAsyncTopLevelAwaitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_IS_GRAPH_ASYNC_TOP_LEVEL_AWAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestIsGraphAsyncTopLevelAwaitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestIsGraphAsyncTopLevelAwaitTestVtable {
        destroy: ModuleTestIsGraphAsyncTopLevelAwaitTest::destroy,
        delete: |p0| unsafe {
            ModuleTestIsGraphAsyncTopLevelAwaitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestIsGraphAsyncTopLevelAwaitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static RESOLVE_SOURCE_RETURN_OBJECT_INVOKED: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn resolve_source_return_object(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    let isolate = Isolate::get_current();
    check!(!specifier.base.base.is_empty(), c"!specifier.IsEmpty()");
    rt::object!(specifier_utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(specifier)));
    check_eq!(
        0,
        strcmp(c"my-mod".as_ptr(), Utf8Value::deref_mut(specifier_utf8)),
        c"0 == strcmp(\"my-mod\", *specifier_utf8)"
    );
    check_eq!(
        0,
        FixedArray::length(Local::<FixedArray>::arrow(&raw const import_attributes)),
        c"0 == import_attributes->Length()"
    );
    *RESOLVE_SOURCE_RETURN_OBJECT_INVOKED.p() = true;
    MaybeLocal::from_local(Object::make(isolate))
}

pub unsafe fn resolve_source_return_object_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Object> {
    resolve_source_return_object(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestIsGraphAsyncImportSourceTest {
    pub base: TestWithContext,
}

impl ModuleTestIsGraphAsyncImportSourceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(f = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).js_source_phase_imports, true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        // Check that v8::Module::is_graph_async() returns false for source
        // phase imports.

        let url = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"www.google.com".as_ptr());
        let source_text = TestWithIsolate::new_string(
            this as *mut TestWithIsolate,
            c"import source modSource from 'my-mod';".as_ptr(),
        );
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(url),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                true,
                Local::<Data>::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        check!(!*RESOLVE_SOURCE_RETURN_OBJECT_INVOKED.p(), c"!resolve_source_return_object_invoked");
        check!(Module::instantiate_module_2(Local::<Module>::arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(|context: usize, specifier: usize, import_attributes: usize, referrer: usize| -> MaybeLocal<Module> {
            rt::same_bytes::<_, Local<Context>>(context);
            rt::same_bytes::<_, Local<String>>(specifier);
            rt::same_bytes::<_, Local<FixedArray>>(import_attributes);
            rt::same_bytes::<_, Local<Module>>(referrer);
            // There is no evaluation phase import.
            unreachable!()
        }), Some(resolve_source_return_object_plain)).is_just(), c"module ->InstantiateModule( context(), [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Module> { UNREACHABLE(); }, ResolveSourceReturnObject) .IsJust()");
        check!(*RESOLVE_SOURCE_RETURN_OBJECT_INVOKED.p(), c"resolve_source_return_object_invoked");
        // is_graph_async should return false
        check_eq_4!(
            Module::is_graph_async(Local::<Module>::arrow(&raw const module)),
            false,
            c"module->IsGraphAsync() == false"
        );
    }
}

pub static MODULE_TEST_IS_GRAPH_ASYNC_IMPORT_SOURCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_is_graph_async_import_source_test_test_info() {
    *MODULE_TEST_IS_GRAPH_ASYNC_IMPORT_SOURCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IsGraphAsyncImportSource".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1239)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1239), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1239), UniquePtrModuleTestIsGraphAsyncImportSourceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestIsGraphAsyncImportSourceTest>, UniquePtrModuleTestIsGraphAsyncImportSourceTest>(TestFactoryImpl::<ModuleTestIsGraphAsyncImportSourceTest>::new_module_test_is_graph_async_import_source_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestIsGraphAsyncImportSourceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_IS_GRAPH_ASYNC_IMPORT_SOURCE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestIsGraphAsyncImportSourceTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestIsGraphAsyncImportSourceTest),
    pub delete: unsafe fn(*mut ModuleTestIsGraphAsyncImportSourceTest),
    pub set_up: unsafe fn(*mut ModuleTestIsGraphAsyncImportSourceTest),
    pub tear_down: unsafe fn(*mut ModuleTestIsGraphAsyncImportSourceTest),
    pub test_body: unsafe fn(*mut ModuleTestIsGraphAsyncImportSourceTest),
    pub setup: unsafe fn(*mut ModuleTestIsGraphAsyncImportSourceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_IS_GRAPH_ASYNC_IMPORT_SOURCE_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestIsGraphAsyncImportSourceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestIsGraphAsyncImportSourceTestVtable {
        destroy: ModuleTestIsGraphAsyncImportSourceTest::destroy,
        delete: |p0| unsafe {
            ModuleTestIsGraphAsyncImportSourceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestIsGraphAsyncImportSourceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test: reset_graph must handle source phase imports that store a
/// JSReceiver (not a Module) in requested_modules. Previously a DCHECK assumed
/// entries were either Undefined or WasmModuleObject, which is too narrow.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestResetGraphWithSourcePhaseImportTest {
    pub base: TestWithContext,
}

impl ModuleTestResetGraphWithSourcePhaseImportTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(f = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).js_source_phase_imports, true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        // A module with both a source phase import and an evaluation phase import.
        // The evaluation phase import will fail to resolve, triggering reset_graph
        // which must safely skip the source phase entry.
        let url = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"www.google.com".as_ptr());
        let source_text = TestWithIsolate::new_string(
            this as *mut TestWithIsolate,
            c"import source modSource from 'source-mod';import val from 'eval-mod';".as_ptr(),
        );
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(url),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                true,
                Local::<Data>::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        // instantiate_module should fail because the evaluation callback fails.
        // The source callback succeeds and returns a plain Object (not a Module).
        // reset_graph then walks requested_modules which contains that plain Object.
        check!(Module::instantiate_module_2(Local::<Module>::arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(|context: usize, specifier: usize, import_attributes: usize, referrer: usize| -> MaybeLocal<Module> {
            rt::same_bytes::<_, Local<Context>>(context);
            rt::same_bytes::<_, Local<String>>(specifier);
            rt::same_bytes::<_, Local<FixedArray>>(import_attributes);
            rt::same_bytes::<_, Local<Module>>(referrer);
            // Fail to resolve the evaluation phase import.
            MaybeLocal::<Module>::new()
        }), Some(|context: usize, specifier: usize, import_attributes: usize, referrer: usize| -> MaybeLocal<Object> {
            rt::same_bytes::<_, Local<Context>>(context);
            rt::same_bytes::<_, Local<String>>(specifier);
            rt::same_bytes::<_, Local<FixedArray>>(import_attributes);
            rt::same_bytes::<_, Local<Module>>(referrer);
            // Return a plain Object for the source phase import.
            MaybeLocal::<Object>::from_local(Object::make(Isolate::get_current()))
        })).is_nothing(), c"module ->InstantiateModule( context(), [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Module> { return {}; }, [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Object> { return Object::New(Isolate::GetCurrent()); }) .IsNothing()");
        // Module should be back to unlinked after the failed instantiation.
        let _cmp = cmp_eq_impl_module_status(
            Module::get_status(Local::<Module>::arrow(&raw const module)),
            ModuleStatus::Uninstantiated,
        );
        rt::check!(_cmp, v8_fatal, c"module->GetStatus() == Module::kUninstantiated");
    }
}

pub static MODULE_TEST_RESET_GRAPH_WITH_SOURCE_PHASE_IMPORT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_reset_graph_with_source_phase_import_test_test_info() {
    *MODULE_TEST_RESET_GRAPH_WITH_SOURCE_PHASE_IMPORT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ResetGraphWithSourcePhaseImport".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1279)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1279), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1279), UniquePtrModuleTestResetGraphWithSourcePhaseImportTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestResetGraphWithSourcePhaseImportTest>, UniquePtrModuleTestResetGraphWithSourcePhaseImportTest>(TestFactoryImpl::<ModuleTestResetGraphWithSourcePhaseImportTest>::new_module_test_reset_graph_with_source_phase_import_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestResetGraphWithSourcePhaseImportTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_RESET_GRAPH_WITH_SOURCE_PHASE_IMPORT_TEST_VTABLE);
        // Regression test: reset_graph must handle source phase imports that store a
        // JSReceiver (not a Module) in requested_modules. Previously a DCHECK assumed
        // entries were either Undefined or WasmModuleObject, which is too narrow.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestResetGraphWithSourcePhaseImportTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestResetGraphWithSourcePhaseImportTest),
    pub delete: unsafe fn(*mut ModuleTestResetGraphWithSourcePhaseImportTest),
    pub set_up: unsafe fn(*mut ModuleTestResetGraphWithSourcePhaseImportTest),
    pub tear_down: unsafe fn(*mut ModuleTestResetGraphWithSourcePhaseImportTest),
    pub test_body: unsafe fn(*mut ModuleTestResetGraphWithSourcePhaseImportTest),
    pub setup: unsafe fn(*mut ModuleTestResetGraphWithSourcePhaseImportTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_RESET_GRAPH_WITH_SOURCE_PHASE_IMPORT_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestResetGraphWithSourcePhaseImportTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestResetGraphWithSourcePhaseImportTestVtable {
        destroy: ModuleTestResetGraphWithSourcePhaseImportTest::destroy,
        delete: |p0| unsafe {
            ModuleTestResetGraphWithSourcePhaseImportTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestResetGraphWithSourcePhaseImportTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestHasTopLevelAwaitTest {
    pub base: TestWithContext,
}

impl ModuleTestHasTopLevelAwaitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"await notExecuted();".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"async_leaf.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let async_leaf_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                Module::has_top_level_await(Local::<Module>::arrow(&raw const async_leaf_module)),
                c"async_leaf_module->HasTopLevelAwait()"
            );
        }
        {
            let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"notExecuted();".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"sync_leaf.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let sync_leaf_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                !Module::has_top_level_await(Local::<Module>::arrow(&raw const sync_leaf_module)),
                c"!sync_leaf_module->HasTopLevelAwait()"
            );
        }
    }
}

pub static MODULE_TEST_HAS_TOP_LEVEL_AWAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_has_top_level_await_test_test_info() {
    *MODULE_TEST_HAS_TOP_LEVEL_AWAIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"HasTopLevelAwait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1323,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1323,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1323,
            ),
            UniquePtrModuleTestHasTopLevelAwaitTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ModuleTestHasTopLevelAwaitTest>,
                    UniquePtrModuleTestHasTopLevelAwaitTest,
                >(
                    TestFactoryImpl::<ModuleTestHasTopLevelAwaitTest>::new_module_test_has_top_level_await_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTestHasTopLevelAwaitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_HAS_TOP_LEVEL_AWAIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestHasTopLevelAwaitTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestHasTopLevelAwaitTest),
    pub delete: unsafe fn(*mut ModuleTestHasTopLevelAwaitTest),
    pub set_up: unsafe fn(*mut ModuleTestHasTopLevelAwaitTest),
    pub tear_down: unsafe fn(*mut ModuleTestHasTopLevelAwaitTest),
    pub test_body: unsafe fn(*mut ModuleTestHasTopLevelAwaitTest),
    pub setup: unsafe fn(*mut ModuleTestHasTopLevelAwaitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_HAS_TOP_LEVEL_AWAIT_TEST_VTABLE: rt::Const<(rt::VTable<ModuleTestHasTopLevelAwaitTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleTestHasTopLevelAwaitTestVtable {
            destroy: ModuleTestHasTopLevelAwaitTest::destroy,
            delete: |p0| unsafe {
                ModuleTestHasTopLevelAwaitTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ModuleTestHasTopLevelAwaitTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestAsyncEvaluatingInEvaluateEntryPointTest {
    pub base: TestWithContext,
}

impl ModuleTestAsyncEvaluatingInEvaluateEntryPointTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test relies on v8::Module::evaluate _not_ performing a microtask
        // checkpoint.
        Isolate::set_microtasks_policy(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            MicrotasksPolicy::Explicit,
        );
        let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"await 0;".as_ptr());
        let origin = module_origin(
            Local::<Value>::from_local(TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"async_leaf.js".as_ptr(),
            )),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let async_leaf_module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const async_leaf_module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == async_leaf_module->GetStatus()");
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const async_leaf_module),
                TestWithContext::context(this as *const TestWithContext),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            )),
            c"async_leaf_module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const async_leaf_module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == async_leaf_module->GetStatus()");
        let promise1 = Local::<Promise>::cast_2(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const async_leaf_module),
            TestWithContext::context(this as *const TestWithContext),
        )));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Evaluated,
            Module::get_status(Local::<Module>::arrow(&raw const async_leaf_module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == async_leaf_module->GetStatus()");
        let promise2 = Local::<Promise>::cast_2(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const async_leaf_module),
            TestWithContext::context(this as *const TestWithContext),
        )));
        let _cmp = cmp_eq_impl_local_2::<Promise, Promise>(&raw const promise1, &raw const promise2);
        rt::check!(_cmp, v8_fatal, c"promise1 == promise2");
        Isolate::perform_microtask_checkpoint(TestWithIsolate::isolate(this as *const TestWithIsolate));
        let _cmp = cmp_eq_impl_promise_state(
            PromiseState::Fulfilled,
            Promise::state(Local::<Promise>::arrow(&raw const promise1)),
        );
        rt::check!(_cmp, v8_fatal, c"v8::Promise::kFulfilled == promise1->State()");
    }
}

pub static MODULE_TEST_ASYNC_EVALUATING_IN_EVALUATE_ENTRY_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_async_evaluating_in_evaluate_entry_point_test_test_info() {
    *MODULE_TEST_ASYNC_EVALUATING_IN_EVALUATE_ENTRY_POINT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AsyncEvaluatingInEvaluateEntryPoint".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1344)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1344), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1344), UniquePtrModuleTestAsyncEvaluatingInEvaluateEntryPointTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestAsyncEvaluatingInEvaluateEntryPointTest>, UniquePtrModuleTestAsyncEvaluatingInEvaluateEntryPointTest>(TestFactoryImpl::<ModuleTestAsyncEvaluatingInEvaluateEntryPointTest>::new_module_test_async_evaluating_in_evaluate_entry_point_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestAsyncEvaluatingInEvaluateEntryPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_ASYNC_EVALUATING_IN_EVALUATE_ENTRY_POINT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestAsyncEvaluatingInEvaluateEntryPointTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestAsyncEvaluatingInEvaluateEntryPointTest),
    pub delete: unsafe fn(*mut ModuleTestAsyncEvaluatingInEvaluateEntryPointTest),
    pub set_up: unsafe fn(*mut ModuleTestAsyncEvaluatingInEvaluateEntryPointTest),
    pub tear_down: unsafe fn(*mut ModuleTestAsyncEvaluatingInEvaluateEntryPointTest),
    pub test_body: unsafe fn(*mut ModuleTestAsyncEvaluatingInEvaluateEntryPointTest),
    pub setup: unsafe fn(*mut ModuleTestAsyncEvaluatingInEvaluateEntryPointTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_ASYNC_EVALUATING_IN_EVALUATE_ENTRY_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestAsyncEvaluatingInEvaluateEntryPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestAsyncEvaluatingInEvaluateEntryPointTestVtable {
        destroy: ModuleTestAsyncEvaluatingInEvaluateEntryPointTest::destroy,
        delete: |p0| unsafe {
            ModuleTestAsyncEvaluatingInEvaluateEntryPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestAsyncEvaluatingInEvaluateEntryPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test data for index-based module resolution
pub static INDEX_MODULES_GLOBAL: rt::Global<VectorModuleGlobal> = rt::Global::zeroed();

pub unsafe fn start_index_modules_global() {
    rt::at_exit!(INDEX_MODULES_GLOBAL.p());
}

pub unsafe fn resolve_module_by_index_callback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let isolate = Isolate::get_current();
    check_le!(
        module_request_index,
        VectorModuleGlobal::size(INDEX_MODULES_GLOBAL.p()),
        c"module_request_index <= index_modules_global.size()"
    );
    MaybeLocal::from_local(PersistentBase::<Module>::get(
        VectorModuleGlobal::index_mut(INDEX_MODULES_GLOBAL.p(), module_request_index) as *const PersistentBase<Module>,
        isolate,
    ))
}

pub unsafe fn resolve_module_by_index_callback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Module> {
    resolve_module_by_index_callback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

pub unsafe fn resolve_source_by_index_unreachable_callback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    unreachable!()
}

pub unsafe fn resolve_source_by_index_unreachable_callback_plain(
    p0: usize,
    p1: usize,
    p2: usize,
) -> MaybeLocal<Object> {
    resolve_source_by_index_unreachable_callback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationByIndexTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleInstantiationByIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let module: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import { x } from './dep1.js';\nexport { y } from './dep2.js';\nexport const z = x;\n".as_ptr(),
            );
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"main.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::get_module_requests(Local::<Module>::arrow(&raw const module));
            check_eq!(
                2,
                FixedArray::length(Local::<FixedArray>::arrow(&raw const module_requests)),
                c"2 == module_requests->Length()"
            );
            // Verify the requests are in expected order
            let module_request_0 =
                FixedArray::get(Local::<FixedArray>::arrow(&raw const module_requests), 0).as_module_request();
            check!(
                Value::strict_equals(
                    Local::<String>::arrow(&TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"./dep1.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::from_local(ModuleRequest::get_specifier(Local::<ModuleRequest>::arrow(
                        &raw const module_request_0
                    )))
                ),
                c"NewString(\"./dep1.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let module_request_1 =
                FixedArray::get(Local::<FixedArray>::arrow(&raw const module_requests), 1).as_module_request();
            check!(
                Value::strict_equals(
                    Local::<String>::arrow(&TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"./dep2.js".as_ptr()
                    )) as *const Value,
                    Local::<Value>::from_local(ModuleRequest::get_specifier(Local::<ModuleRequest>::arrow(
                        &raw const module_request_1
                    )))
                ),
                c"NewString(\"./dep2.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
        }
        // Create dependency modules to be resolved by index
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"export const x = 42;".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"dep1.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let mut dep1 = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            VectorModuleGlobal::emplace_back_7::<*mut Isolate, Local<Module>, Isolate, *mut Local<Module>>(
                INDEX_MODULES_GLOBAL.p(),
                &mut TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut dep1,
            );
        }
        {
            let source_text =
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"export const y = 24;".as_ptr());
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"dep2.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let mut dep2 = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            VectorModuleGlobal::emplace_back_7::<*mut Isolate, Local<Module>, Isolate, *mut Local<Module>>(
                INDEX_MODULES_GLOBAL.p(),
                &mut TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut dep2,
            );
        }
        // Instantiate using index-based callback
        check!(Maybe::<bool>::from_just_move(&mut Module::instantiate_module(Local::<Module>::arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(resolve_module_by_index_callback_plain), Some(resolve_source_by_index_unreachable_callback_plain))), c"module ->InstantiateModule(context(), ResolveModuleByIndexCallback, ResolveSourceByIndexUnreachableCallback) .FromJust()");
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        // Verify evaluation works
        let mut result = MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Evaluated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise = Local::<Promise>::cast(MaybeLocal::<Value>::to_local_checked(&raw mut result));
        let _cmp = cmp_eq_impl_promise_state(
            Promise::state(Local::<Promise>::arrow(&raw const promise)),
            PromiseState::Fulfilled,
        );
        rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kFulfilled");
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check_eq!(42, Maybe::<i32>::to_checked(&Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&Module::get_module_namespace(Local::<Module>::arrow(&raw const module), ModuleImportPhase::Evaluation).as_()), TestWithContext::context(this as *const TestWithContext), Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"z".as_ptr()))))), TestWithContext::context(this as *const TestWithContext))), c"42 == module->GetModuleNamespace() .As<v8::Object>() ->Get(context(), NewString(\"z\")) .ToLocalChecked() ->Int32Value(context()) .ToChecked()");
        check_eq!(24, Maybe::<i32>::to_checked(&Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&Module::get_module_namespace(Local::<Module>::arrow(&raw const module), ModuleImportPhase::Evaluation).as_()), TestWithContext::context(this as *const TestWithContext), Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"y".as_ptr()))))), TestWithContext::context(this as *const TestWithContext))), c"24 == module->GetModuleNamespace() .As<v8::Object>() ->Get(context(), NewString(\"y\")) .ToLocalChecked() ->Int32Value(context()) .ToChecked()");
        // Clean up
        for mod_ in rt::each(
            VectorModuleGlobal::begin_mut(INDEX_MODULES_GLOBAL.p()).__i,
            VectorModuleGlobal::end_mut(INDEX_MODULES_GLOBAL.p()).__i,
        ) {
            PersistentBase::<Module>::reset(mod_ as *mut PersistentBase<Module>);
        }
        VectorModuleGlobal::clear_2(INDEX_MODULES_GLOBAL.p());
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_by_index_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleInstantiationByIndex".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1389)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1389), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1389), UniquePtrModuleTestModuleInstantiationByIndexTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleInstantiationByIndexTest>, UniquePtrModuleTestModuleInstantiationByIndexTest>(TestFactoryImpl::<ModuleTestModuleInstantiationByIndexTest>::new_module_test_module_instantiation_by_index_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleInstantiationByIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationByIndexTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleInstantiationByIndexTest),
    pub delete: unsafe fn(*mut ModuleTestModuleInstantiationByIndexTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleInstantiationByIndexTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleInstantiationByIndexTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleInstantiationByIndexTest),
    pub setup: unsafe fn(*mut ModuleTestModuleInstantiationByIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleInstantiationByIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleInstantiationByIndexTestVtable {
        destroy: ModuleTestModuleInstantiationByIndexTest::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleInstantiationByIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleInstantiationByIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static RESOLVE_MODULE_BY_INDEX_FAILURE_CALLED: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn resolve_module_by_index_failure_callback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    check!(!*RESOLVE_MODULE_BY_INDEX_FAILURE_CALLED.p(), c"!resolve_module_by_index_failure_called");
    *RESOLVE_MODULE_BY_INDEX_FAILURE_CALLED.p() = true;
    let isolate = Isolate::get_current();
    let mut message = rt::room!(string);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        add_str(t_2.p(), c"module ".as_ptr(), {
            to_string_usize(t.p(), module_request_index);
            t.live()
        });
        add_str_string(&raw mut message, t_2.live(), c" not found".as_ptr());
    }
    let _message = rt::guard(&raw mut message);
    Isolate::throw_exception(
        isolate,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            string::c_str(&raw const message),
            NewStringType::Normal,
            -1,
        ))),
    );
    MaybeLocal::new()
}

pub unsafe fn resolve_module_by_index_failure_callback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Module> {
    resolve_module_by_index_failure_callback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationByIndexFailureTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleInstantiationByIndexFailureTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let module: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import './dep1.js';\nimport './dep2.js';\nimport './dep3.js';".as_ptr(),
            );
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"main.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::get_module_requests(Local::<Module>::arrow(&raw const module));
            check_eq!(
                3,
                FixedArray::length(Local::<FixedArray>::arrow(&raw const module_requests)),
                c"3 == module_requests->Length()"
            );
        }
        // Instantiation should fail and the callback should only be called once.
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            check!(Module::instantiate_module(Local::<Module>::arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(resolve_module_by_index_failure_callback_plain), Some(resolve_source_by_index_unreachable_callback_plain)).is_nothing(), c"module ->InstantiateModule(context(), ResolveModuleByIndexFailureCallback, ResolveSourceByIndexUnreachableCallback) .IsNothing()");
            check!(TryCatch::has_caught(inner_try_catch), c"inner_try_catch.HasCaught()");
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&TryCatch::exception(inner_try_catch)),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"module 0 not found".as_ptr()
                    ))
                ),
                c"inner_try_catch.Exception()->StrictEquals( NewString(\"module 0 not found\"))"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        // Should not leak to the outer try-catch.
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_FAILURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_by_index_failure_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_FAILURE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleInstantiationByIndexFailure".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1486)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1486), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1486), UniquePtrModuleTestModuleInstantiationByIndexFailureTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleInstantiationByIndexFailureTest>, UniquePtrModuleTestModuleInstantiationByIndexFailureTest>(TestFactoryImpl::<ModuleTestModuleInstantiationByIndexFailureTest>::new_module_test_module_instantiation_by_index_failure_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleInstantiationByIndexFailureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_FAILURE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationByIndexFailureTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleInstantiationByIndexFailureTest),
    pub delete: unsafe fn(*mut ModuleTestModuleInstantiationByIndexFailureTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleInstantiationByIndexFailureTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleInstantiationByIndexFailureTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleInstantiationByIndexFailureTest),
    pub setup: unsafe fn(*mut ModuleTestModuleInstantiationByIndexFailureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_FAILURE_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleInstantiationByIndexFailureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleInstantiationByIndexFailureTestVtable {
        destroy: ModuleTestModuleInstantiationByIndexFailureTest::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleInstantiationByIndexFailureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleInstantiationByIndexFailureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static RESOLVE_SOURCE_BY_INDEX_FAILURE_CALLED: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn resolve_source_by_index_failure_callback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    check!(!*RESOLVE_SOURCE_BY_INDEX_FAILURE_CALLED.p(), c"!resolve_source_by_index_failure_called");
    *RESOLVE_SOURCE_BY_INDEX_FAILURE_CALLED.p() = true;
    let isolate = Isolate::get_current();
    let mut message = rt::room!(string);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        add_str(t_2.p(), c"module source ".as_ptr(), {
            to_string_usize(t.p(), module_request_index);
            t.live()
        });
        add_str_string(&raw mut message, t_2.live(), c" not found".as_ptr());
    }
    let _message = rt::guard(&raw mut message);
    Isolate::throw_exception(
        isolate,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            string::c_str(&raw const message),
            NewStringType::Normal,
            -1,
        ))),
    );
    MaybeLocal::new()
}

pub unsafe fn resolve_source_by_index_failure_callback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Object> {
    resolve_source_by_index_failure_callback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

pub unsafe fn resolve_module_by_index_unreachable_callback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    unreachable!()
}

pub unsafe fn resolve_module_by_index_unreachable_callback_plain(
    p0: usize,
    p1: usize,
    p2: usize,
) -> MaybeLocal<Module> {
    resolve_module_by_index_unreachable_callback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationByIndexWithSourceFaliureTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleInstantiationByIndexWithSourceFaliureTest {
    pub unsafe fn test_body(this: *mut Self) {
        let prev_import_attributes = V8_FLAGS.js_source_phase_imports.to_bool();
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).js_source_phase_imports, true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let module: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import source mod from './foo.wasm;'\nexport { mod };\n".as_ptr(),
            );
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"main.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::get_module_requests(Local::<Module>::arrow(&raw const module));
            check_eq!(
                1,
                FixedArray::length(Local::<FixedArray>::arrow(&raw const module_requests)),
                c"1 == module_requests->Length()"
            );
        }
        // Instantiation should fail and the callback should only be called once.
        {
            rt::object!(
                inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate))
            );
            check!(Module::instantiate_module(Local::<Module>::arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(resolve_module_by_index_unreachable_callback_plain), Some(resolve_source_by_index_failure_callback_plain)).is_nothing(), c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback, ResolveSourceByIndexFailureCallback) .IsNothing()");
            check!(TryCatch::has_caught(inner_try_catch), c"inner_try_catch.HasCaught()");
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&TryCatch::exception(inner_try_catch)),
                    Local::<Value>::from_local(TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"module source 0 not found".as_ptr()
                    ))
                ),
                c"inner_try_catch.Exception()->StrictEquals( NewString(\"module source 0 not found\"))"
            );
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        }
        // Should not leak to the outer try-catch.
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).js_source_phase_imports, prev_import_attributes);
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_FALIURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_by_index_with_source_faliure_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_FALIURE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleInstantiationByIndexWithSourceFaliure".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1543)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1543), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1543), UniquePtrModuleTestModuleInstantiationByIndexWithSourceFaliureTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleInstantiationByIndexWithSourceFaliureTest>, UniquePtrModuleTestModuleInstantiationByIndexWithSourceFaliureTest>(TestFactoryImpl::<ModuleTestModuleInstantiationByIndexWithSourceFaliureTest>::new_module_test_module_instantiation_by_index_with_source_faliure_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleInstantiationByIndexWithSourceFaliureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_FALIURE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationByIndexWithSourceFaliureTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceFaliureTest),
    pub delete: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceFaliureTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceFaliureTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceFaliureTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceFaliureTest),
    pub setup:
        unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceFaliureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_FALIURE_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleInstantiationByIndexWithSourceFaliureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleInstantiationByIndexWithSourceFaliureTestVtable {
        destroy: ModuleTestModuleInstantiationByIndexWithSourceFaliureTest::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleInstantiationByIndexWithSourceFaliureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleInstantiationByIndexWithSourceFaliureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The bytes of a minimal WebAssembly module.
pub static MINIMAL_WASM_MODULE_BYTES: rt::Const<[u8; 8]> = rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);

pub static RESOLVE_SOURCE_BY_INDEX_CALLED: rt::Global<bool> = rt::Global::new(false);

pub static WASM_MODULE_GLOBAL: rt::Global<Global<Object>> = rt::Global::zeroed();

pub unsafe fn start_wasm_module_global() {
    rt::at_exit!(WASM_MODULE_GLOBAL.p());
}

pub unsafe fn resolve_source_by_index_callback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    check!(!*RESOLVE_SOURCE_BY_INDEX_CALLED.p(), c"!resolve_source_by_index_called");
    *RESOLVE_SOURCE_BY_INDEX_CALLED.p() = true;
    let isolate = Isolate::get_current();
    MaybeLocal::from_local(PersistentBase::<Object>::get(
        WASM_MODULE_GLOBAL.p() as *const PersistentBase<Object>,
        isolate,
    ))
}

pub unsafe fn resolve_source_by_index_callback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Object> {
    resolve_source_by_index_callback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationByIndexWithSourceTest {
    pub base: TestWithContext,
}

impl ModuleTestModuleInstantiationByIndexWithSourceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let prev_import_attributes = V8_FLAGS.js_source_phase_imports.to_bool();
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).js_source_phase_imports, true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let module: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"import source mod from './foo.wasm';\nexport { mod };\n".as_ptr(),
            );
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"main.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_text,
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp = cmp_eq_impl_module_status(
                ModuleStatus::Uninstantiated,
                Module::get_status(Local::<Module>::arrow(&raw const module)),
            );
            rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = Module::get_module_requests(Local::<Module>::arrow(&raw const module));
            check_eq!(
                1,
                FixedArray::length(Local::<FixedArray>::arrow(&raw const module_requests)),
                c"1 == module_requests->Length()"
            );
            let module_request_0 =
                FixedArray::get(Local::<FixedArray>::arrow(&raw const module_requests), 0).as_module_request();
            check!(
                Value::strict_equals(
                    Local::<String>::arrow(&TestWithIsolate::new_string(
                        this as *mut TestWithIsolate,
                        c"./foo.wasm".as_ptr()
                    )) as *const Value,
                    Local::<Value>::from_local(ModuleRequest::get_specifier(Local::<ModuleRequest>::arrow(
                        &raw const module_request_0
                    )))
                ),
                c"NewString(\"./foo.wasm\") ->StrictEquals(module_request_0->GetSpecifier())"
            );
            let _cmp = cmp_eq_impl_module_import_phase(
                ModuleImportPhase::Source,
                ModuleRequest::get_phase(Local::<ModuleRequest>::arrow(&raw const module_request_0)),
            );
            rt::check!(_cmp, v8_fatal, c"v8::ModuleImportPhase::kSource == module_request_0->GetPhase()");
        }
        let wasm_module = MaybeLocal::<WasmModuleObject>::to_local_checked(&mut WasmModuleObject::compile(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            span::<u8, *const u8>::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
        ));
        PersistentBase::<Object>::reset_with_isolate_2::<WasmModuleObject>(
            WASM_MODULE_GLOBAL.p() as *mut PersistentBase<Object>,
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw const wasm_module,
        );
        // Instantiate using index-based callback
        check!(Maybe::<bool>::from_just_move(&mut Module::instantiate_module(Local::<Module>::arrow(&raw const module), TestWithContext::context(this as *const TestWithContext), Some(resolve_module_by_index_unreachable_callback_plain), Some(resolve_source_by_index_callback_plain))), c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback, ResolveSourceByIndexCallback) .FromJust()");
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        // Verify evaluation works
        let mut result = MaybeLocal::<Value>::from_maybe_local::<Promise>(Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Evaluated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
        let promise = Local::<Promise>::cast(MaybeLocal::<Value>::to_local_checked(&raw mut result));
        let _cmp = cmp_eq_impl_promise_state(
            Promise::state(Local::<Promise>::arrow(&raw const promise)),
            PromiseState::Fulfilled,
        );
        rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kFulfilled");
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        let mod_ = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(
                &Module::get_module_namespace(Local::<Module>::arrow(&raw const module), ModuleImportPhase::Evaluation)
                    .as_(),
            ),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"mod".as_ptr())),
        ));
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&raw const mod_),
                Local::<Value>::from_local_object(PersistentBase::<Object>::get(
                    WASM_MODULE_GLOBAL.p() as *const PersistentBase<Object>,
                    TestWithIsolate::isolate(this as *const TestWithIsolate)
                ))
            ),
            c"mod->StrictEquals(wasm_module_global.Get(isolate()))"
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).js_source_phase_imports, prev_import_attributes);
        PersistentBase::<Object>::reset(WASM_MODULE_GLOBAL.p() as *mut PersistentBase<Object>);
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_by_index_with_source_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ModuleInstantiationByIndexWithSource".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1599)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1599), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1599), UniquePtrModuleTestModuleInstantiationByIndexWithSourceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestModuleInstantiationByIndexWithSourceTest>, UniquePtrModuleTestModuleInstantiationByIndexWithSourceTest>(TestFactoryImpl::<ModuleTestModuleInstantiationByIndexWithSourceTest>::new_module_test_module_instantiation_by_index_with_source_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestModuleInstantiationByIndexWithSourceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationByIndexWithSourceTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceTest),
    pub delete: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceTest),
    pub set_up: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceTest),
    pub tear_down: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceTest),
    pub test_body: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceTest),
    pub setup: unsafe fn(*mut ModuleTestModuleInstantiationByIndexWithSourceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestModuleInstantiationByIndexWithSourceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestModuleInstantiationByIndexWithSourceTestVtable {
        destroy: ModuleTestModuleInstantiationByIndexWithSourceTest::destroy,
        delete: |p0| unsafe {
            ModuleTestModuleInstantiationByIndexWithSourceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestModuleInstantiationByIndexWithSourceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSourceTextModuleGetResourceNameTest {
    pub base: TestWithContext,
}

impl ModuleTestSourceTextModuleGetResourceNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let resource_name = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"test-module.js".as_ptr());
        let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"export const x = 42;".as_ptr());
        let origin = module_origin(
            Local::<Value>::from_local(resource_name),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        // get_resource_name should work in all module states
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Evaluated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_source_text_module_get_resource_name_test_test_info() {
    *MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SourceTextModuleGetResourceName".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1659)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1659), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1659), UniquePtrModuleTestSourceTextModuleGetResourceNameTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestSourceTextModuleGetResourceNameTest>, UniquePtrModuleTestSourceTextModuleGetResourceNameTest>(TestFactoryImpl::<ModuleTestSourceTextModuleGetResourceNameTest>::new_module_test_source_text_module_get_resource_name_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestSourceTextModuleGetResourceNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSourceTextModuleGetResourceNameTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameTest),
    pub delete: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameTest),
    pub set_up: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameTest),
    pub tear_down: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameTest),
    pub test_body: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameTest),
    pub setup: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestSourceTextModuleGetResourceNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestSourceTextModuleGetResourceNameTestVtable {
        destroy: ModuleTestSourceTextModuleGetResourceNameTest::destroy,
        delete: |p0| unsafe {
            ModuleTestSourceTextModuleGetResourceNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestSourceTextModuleGetResourceNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSourceTextModuleGetResourceNameNonStringTest {
    pub base: TestWithContext,
}

impl ModuleTestSourceTextModuleGetResourceNameNonStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let resource_name =
            Local::<Value>::from_local_primitive(undefined(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let source_text = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"export const x = 42;".as_ptr());
        let origin = module_origin(resource_name, TestWithIsolate::isolate(this as *const TestWithIsolate));
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        // get_resource_name should work in all module states
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                resource_name
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                resource_name
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Evaluated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                resource_name
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_NON_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_source_text_module_get_resource_name_non_string_test_test_info() {
    *MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_NON_STRING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SourceTextModuleGetResourceNameNonString".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1685)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1685), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1685), UniquePtrModuleTestSourceTextModuleGetResourceNameNonStringTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestSourceTextModuleGetResourceNameNonStringTest>, UniquePtrModuleTestSourceTextModuleGetResourceNameNonStringTest>(TestFactoryImpl::<ModuleTestSourceTextModuleGetResourceNameNonStringTest>::new_module_test_source_text_module_get_resource_name_non_string_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestSourceTextModuleGetResourceNameNonStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_NON_STRING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSourceTextModuleGetResourceNameNonStringTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameNonStringTest),
    pub delete: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameNonStringTest),
    pub set_up: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameNonStringTest),
    pub tear_down: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameNonStringTest),
    pub test_body: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameNonStringTest),
    pub setup:
        unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameNonStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_NON_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestSourceTextModuleGetResourceNameNonStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestSourceTextModuleGetResourceNameNonStringTestVtable {
        destroy: ModuleTestSourceTextModuleGetResourceNameNonStringTest::destroy,
        delete: |p0| unsafe {
            ModuleTestSourceTextModuleGetResourceNameNonStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestSourceTextModuleGetResourceNameNonStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSourceTextModuleGetResourceNameInErrorTest {
    pub base: TestWithContext,
}

impl ModuleTestSourceTextModuleGetResourceNameInErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let resource_name = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"test-module.js".as_ptr());
        let source_text =
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"throw new Error('module error');".as_ptr());
        let origin = module_origin(
            Local::<Value>::from_local(resource_name),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                source_text,
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Errored,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_source_text_module_get_resource_name_in_error_test_test_info() {
    *MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SourceTextModuleGetResourceNameInError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1711,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1711,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1711,
            ),
            UniquePtrModuleTestSourceTextModuleGetResourceNameInErrorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ModuleTestSourceTextModuleGetResourceNameInErrorTest>,
                    UniquePtrModuleTestSourceTextModuleGetResourceNameInErrorTest,
                >(TestFactoryImpl::<
                    ModuleTestSourceTextModuleGetResourceNameInErrorTest,
                >::new_module_test_source_text_module_get_resource_name_in_error_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTestSourceTextModuleGetResourceNameInErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSourceTextModuleGetResourceNameInErrorTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameInErrorTest),
    pub delete: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameInErrorTest),
    pub set_up: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameInErrorTest),
    pub tear_down: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameInErrorTest),
    pub test_body: unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameInErrorTest),
    pub setup:
        unsafe fn(*mut ModuleTestSourceTextModuleGetResourceNameInErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestSourceTextModuleGetResourceNameInErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestSourceTextModuleGetResourceNameInErrorTestVtable {
        destroy: ModuleTestSourceTextModuleGetResourceNameInErrorTest::destroy,
        delete: |p0| unsafe {
            ModuleTestSourceTextModuleGetResourceNameInErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestSourceTextModuleGetResourceNameInErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSyntheticModuleGetResourceNameTest {
    pub base: TestWithContext,
}

impl ModuleTestSyntheticModuleGetResourceNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let resource_name = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"synthetic-module".as_ptr());
        let module = Module::create_synthetic_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            resource_name,
            &span::<Local<String>, *const Local<String>>::new(),
            Some(|context: usize, module: usize| -> MaybeLocal<Promise> {
                let context: Local<Context> = rt::same_bytes(context);
                rt::same_bytes::<_, Local<Module>>(module);
                // Do nothing.
                let resolver = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(context));
                Maybe::<bool>::to_checked(&PromiseResolver::resolve(
                    Local::<PromiseResolver>::arrow(&raw const resolver),
                    context,
                    Local::<Value>::from_local_primitive(undefined(Isolate::get_current())),
                ));
                MaybeLocal::<Promise>::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(
                    &raw const resolver,
                )))
            }),
            Local::<Data>::new(),
        );
        // get_resource_name should work in all module states
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Evaluated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kEvaluated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_synthetic_module_get_resource_name_test_test_info() {
    *MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SyntheticModuleGetResourceName".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1736)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1736), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1736), UniquePtrModuleTestSyntheticModuleGetResourceNameTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestSyntheticModuleGetResourceNameTest>, UniquePtrModuleTestSyntheticModuleGetResourceNameTest>(TestFactoryImpl::<ModuleTestSyntheticModuleGetResourceNameTest>::new_module_test_synthetic_module_get_resource_name_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestSyntheticModuleGetResourceNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSyntheticModuleGetResourceNameTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameTest),
    pub delete: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameTest),
    pub set_up: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameTest),
    pub tear_down: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameTest),
    pub test_body: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameTest),
    pub setup: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestSyntheticModuleGetResourceNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestSyntheticModuleGetResourceNameTestVtable {
        destroy: ModuleTestSyntheticModuleGetResourceNameTest::destroy,
        delete: |p0| unsafe {
            ModuleTestSyntheticModuleGetResourceNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestSyntheticModuleGetResourceNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSyntheticModuleGetResourceNameInErrorTest {
    pub base: TestWithContext,
}

impl ModuleTestSyntheticModuleGetResourceNameInErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let resource_name = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"synthetic-module".as_ptr());
        let module = Module::create_synthetic_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            resource_name,
            &span::<Local<String>, *const Local<String>>::new(),
            Some(|context: usize, module: usize| -> MaybeLocal<Promise> {
                rt::same_bytes::<_, Local<Context>>(context);
                rt::same_bytes::<_, Local<Module>>(module);
                // Throw an error.
                let isolate = Isolate::get_current();
                Isolate::throw_exception(
                    isolate,
                    Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<23, 23>(
                        isolate,
                        rt::literal(b"synthetic module error\0"),
                        NewStringType::Normal,
                    )),
                );
                MaybeLocal::<Promise>::new()
            }),
            Local::<Data>::new(),
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Uninstantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            )),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Instantiated,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kInstantiated == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        check!(
            Module::evaluate(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext)
            )
            .is_empty(),
            c"module->Evaluate(context()).IsEmpty()"
        );
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Errored,
            Module::get_status(Local::<Module>::arrow(&raw const module)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&Module::get_resource_name(Local::<Module>::arrow(&raw const module))),
                Local::<Value>::from_local(resource_name)
            ),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_synthetic_module_get_resource_name_in_error_test_test_info() {
    *MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SyntheticModuleGetResourceNameInError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1766,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1766,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1766,
            ),
            UniquePtrModuleTestSyntheticModuleGetResourceNameInErrorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ModuleTestSyntheticModuleGetResourceNameInErrorTest>,
                    UniquePtrModuleTestSyntheticModuleGetResourceNameInErrorTest,
                >(TestFactoryImpl::<
                    ModuleTestSyntheticModuleGetResourceNameInErrorTest,
                >::new_module_test_synthetic_module_get_resource_name_in_error_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTestSyntheticModuleGetResourceNameInErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestSyntheticModuleGetResourceNameInErrorTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameInErrorTest),
    pub delete: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameInErrorTest),
    pub set_up: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameInErrorTest),
    pub tear_down: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameInErrorTest),
    pub test_body: unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameInErrorTest),
    pub setup:
        unsafe fn(*mut ModuleTestSyntheticModuleGetResourceNameInErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestSyntheticModuleGetResourceNameInErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestSyntheticModuleGetResourceNameInErrorTestVtable {
        destroy: ModuleTestSyntheticModuleGetResourceNameInErrorTest::destroy,
        delete: |p0| unsafe {
            ModuleTestSyntheticModuleGetResourceNameInErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestSyntheticModuleGetResourceNameInErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static GLOBAL_USE_COUNTS: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn mock_use_counter_callback(isolate: *mut Isolate, feature: UseCounterFeature) {
    let p = (*GLOBAL_USE_COUNTS.p()).offset(feature as isize);
    *p = (*p).wrapping_add(1);
}

pub unsafe fn mock_use_counter_callback_plain(p0: *mut Isolate, p1: u32) {
    mock_use_counter_callback(p0, UseCounterFeature::from_raw(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestExportStarMissingDefaultUseCounterTest {
    pub base: TestWithContext,
}

impl ModuleTestExportStarMissingDefaultUseCounterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
            [0; UseCounterFeature::UseCounterFeatureCount as usize];
        *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
        Isolate::set_use_counter_callback(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(mock_use_counter_callback_plain),
        );
        let namespace = move |source_text: *const i8| -> Local<Object> {
            let origin = module_origin(
                Local::<Value>::from_local(TestWithIsolate::new_string(
                    this as *mut TestWithIsolate,
                    c"file.js".as_ptr(),
                )),
                TestWithIsolate::isolate(this as *const TestWithIsolate),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(this as *mut TestWithIsolate, source_text),
                    &raw const origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                )),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
            ));
            MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(
                Local::<Value>::arrow(&Module::get_module_namespace(
                    Local::<Module>::arrow(&raw const module),
                    ModuleImportPhase::Evaluation,
                )),
                TestWithContext::context(this as *const TestWithContext),
            ))
        };
        let get = move |ns: Local<Object>, name: *const i8| {
            MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&raw const ns),
                TestWithContext::context(this as *const TestWithContext),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, name)),
            ))
        };
        let star: Local<Object> = namespace(c"export * from 'export default 1; export const a = 2;';".as_ptr());
        check!(
            Value::is_undefined(Local::<Value>::arrow(&get(star, c"default".as_ptr()))),
            c"Get(star, \"default\")->IsUndefined()"
        );
        check_eq!(1, use_counts[187], c"1 == use_counts[kCounter]");
        // Non-default export
        use_counts[187] = 0;
        check!(
            Value::is_undefined(Local::<Value>::arrow(&get(star, c"missing".as_ptr()))),
            c"Get(star, \"missing\")->IsUndefined()"
        );
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // Explicit default export
        use_counts[187] = 0;
        let own_default: Local<Object> = namespace(c"export * from 'export default 1;'; export default 2;".as_ptr());
        check!(
            !Value::is_undefined(Local::<Value>::arrow(&get(own_default, c"default".as_ptr()))),
            c"!Get(own_default, \"default\")->IsUndefined()"
        );
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // No `export * from`
        use_counts[187] = 0;
        let no_star: Local<Object> = namespace(c"export const a = 1;".as_ptr());
        check!(
            Value::is_undefined(Local::<Value>::arrow(&get(no_star, c"default".as_ptr()))),
            c"Get(no_star, \"default\")->IsUndefined()"
        );
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // `export * as ns from` is not `export * from`
        use_counts[187] = 0;
        let star_as: Local<Object> = namespace(c"export * as ns from 'export default 1;';".as_ptr());
        check!(
            Value::is_undefined(Local::<Value>::arrow(&get(star_as, c"default".as_ptr()))),
            c"Get(star_as, \"default\")->IsUndefined()"
        );
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // `export {a} from` is not `export * from`
        use_counts[187] = 0;
        let indirect: Local<Object> = namespace(c"export {a} from 'export const a = 1;';".as_ptr());
        check!(
            Value::is_undefined(Local::<Value>::arrow(&get(indirect, c"default".as_ptr()))),
            c"Get(indirect, \"default\")->IsUndefined()"
        );
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // A synthetic module (e.g. a JSON module) has no `export * from`.
        use_counts[187] = 0;
        let synthetic = Module::create_synthetic_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"synthetic".as_ptr()),
            &span::<Local<String>, *const Local<String>>::new(),
            Some(|context: usize, module: usize| -> MaybeLocal<Promise> {
                let context: Local<Context> = rt::same_bytes(context);
                rt::same_bytes::<_, Local<Module>>(module);
                let resolver = MaybeLocal::<PromiseResolver>::to_local_checked(&mut PromiseResolver::make(context));
                Maybe::<bool>::to_checked(&PromiseResolver::resolve(
                    Local::<PromiseResolver>::arrow(&raw const resolver),
                    context,
                    Local::<Value>::from_local_primitive(undefined(Isolate::get_current())),
                ));
                MaybeLocal::<Promise>::from_local(PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(
                    &raw const resolver,
                )))
            }),
            Local::<Data>::new(),
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module(
                Local::<Module>::arrow(&raw const synthetic),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            )),
            c"synthetic ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const synthetic),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let synthetic_ns = MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(
            Local::<Value>::arrow(&Module::get_module_namespace(
                Local::<Module>::arrow(&raw const synthetic),
                ModuleImportPhase::Evaluation,
            )),
            TestWithContext::context(this as *const TestWithContext),
        ));
        check!(
            Value::is_undefined(Local::<Value>::arrow(&get(synthetic_ns, c"default".as_ptr()))),
            c"Get(synthetic_ns, \"default\")->IsUndefined()"
        );
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // `ns.default` access in the module code itself
        use_counts[187] = 0;
        let direct: Local<Object> = namespace(
            c"import * as ns from 'export * from \"export default 1;\";';export const result = ns.default;".as_ptr(),
        );
        check!(
            Value::is_undefined(Local::<Value>::arrow(&get(direct, c"result".as_ptr()))),
            c"Get(direct, \"result\")->IsUndefined()"
        );
        check_eq!(1, use_counts[187], c"1 == use_counts[kCounter]");
        // Computed property access
        use_counts[187] = 0;
        let computed: Local<Object> = namespace(
            c"import * as ns from 'export * from \"export default 1;\";';export const result = ns['defa' + 'ult'];"
                .as_ptr(),
        );
        check!(
            Value::is_undefined(Local::<Value>::arrow(&get(computed, c"result".as_ptr()))),
            c"Get(computed, \"result\")->IsUndefined()"
        );
        check_le_2!(1, use_counts[187], c"1 <= use_counts[kCounter]");
        // `"default" in`
        use_counts[187] = 0;
        let has: Local<Object> = namespace(
            c"import * as ns from 'export * from \"export default 1;\";';export const result = 'default' in ns;"
                .as_ptr(),
        );
        check!(
            Value::is_false(Local::<Value>::arrow(&get(has, c"result".as_ptr()))),
            c"Get(has, \"result\")->IsFalse()"
        );
        check_le_2!(1, use_counts[187], c"1 <= use_counts[kCounter]");
        // `"other" in`
        use_counts[187] = 0;
        let has_other: Local<Object> = namespace(
            c"import * as ns from 'export * from \"export default 1;\";';export const result = 'missing' in ns;"
                .as_ptr(),
        );
        check!(
            Value::is_false(Local::<Value>::arrow(&get(has_other, c"result".as_ptr()))),
            c"Get(has_other, \"result\")->IsFalse()"
        );
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // `"default" in` but with no `export * from`
        use_counts[187] = 0;
        let has_no_star: Local<Object> =
            namespace(c"import * as ns from 'export const a = 1;';export const result = 'default' in ns;".as_ptr());
        check!(
            Value::is_false(Local::<Value>::arrow(&get(has_no_star, c"result".as_ptr()))),
            c"Get(has_no_star, \"result\")->IsFalse()"
        );
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // On the prototype chain
        use_counts[187] = 0;
        let proto: Local<Object> = namespace(c"import * as ns from 'export * from \"export default 1;\";';export const result = Object.create(ns).default;".as_ptr());
        check!(
            Value::is_undefined(Local::<Value>::arrow(&get(proto, c"result".as_ptr()))),
            c"Get(proto, \"result\")->IsUndefined()"
        );
        check_le_2!(1, use_counts[187], c"1 <= use_counts[kCounter]");
        *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
    }
}

pub static MODULE_TEST_EXPORT_STAR_MISSING_DEFAULT_USE_COUNTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_export_star_missing_default_use_counter_test_test_info() {
    *MODULE_TEST_EXPORT_STAR_MISSING_DEFAULT_USE_COUNTER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ExportStarMissingDefaultUseCounter".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1802)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1802), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 1802), UniquePtrModuleTestExportStarMissingDefaultUseCounterTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestExportStarMissingDefaultUseCounterTest>, UniquePtrModuleTestExportStarMissingDefaultUseCounterTest>(TestFactoryImpl::<ModuleTestExportStarMissingDefaultUseCounterTest>::new_module_test_export_star_missing_default_use_counter_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestExportStarMissingDefaultUseCounterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_EXPORT_STAR_MISSING_DEFAULT_USE_COUNTER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestExportStarMissingDefaultUseCounterTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestExportStarMissingDefaultUseCounterTest),
    pub delete: unsafe fn(*mut ModuleTestExportStarMissingDefaultUseCounterTest),
    pub set_up: unsafe fn(*mut ModuleTestExportStarMissingDefaultUseCounterTest),
    pub tear_down: unsafe fn(*mut ModuleTestExportStarMissingDefaultUseCounterTest),
    pub test_body: unsafe fn(*mut ModuleTestExportStarMissingDefaultUseCounterTest),
    pub setup: unsafe fn(*mut ModuleTestExportStarMissingDefaultUseCounterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_EXPORT_STAR_MISSING_DEFAULT_USE_COUNTER_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestExportStarMissingDefaultUseCounterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestExportStarMissingDefaultUseCounterTestVtable {
        destroy: ModuleTestExportStarMissingDefaultUseCounterTest::destroy,
        delete: |p0| unsafe {
            ModuleTestExportStarMissingDefaultUseCounterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestExportStarMissingDefaultUseCounterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Evaluating a deferred module from inside an embedder API callback must not
// leave the module's exception pending on the isolate while the top-level
// capability is rejected. V8 calls HostPromiseRejectionTracker from that
// rejection, and the host is entitled to call back into V8 -- including into
// paths that assert no exception is pending. See crbug.com/550083806.

pub static DEFERRED_THROWING_DEPENDENCY: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_deferred_throwing_dependency() {
    rt::at_exit!(DEFERRED_THROWING_DEPENDENCY.p());
}

pub unsafe fn resolve_deferred_throwing_dependency(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    MaybeLocal::from_local(PersistentBase::<Module>::get(
        DEFERRED_THROWING_DEPENDENCY.p() as *const PersistentBase<Module>,
        Isolate::get_current(),
    ))
}

pub unsafe fn resolve_deferred_throwing_dependency_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
    resolve_deferred_throwing_dependency(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub static DEFERRED_REJECTIONS_REPORTED: rt::Global<i32> = rt::Global::new(0);

/// Models what an embedder does from its rejection hook: build an Error, which
/// enters a no-exception API scope and captures a stack trace over the frames
/// that are still live -- here, including the API callback below.
pub unsafe fn record_rejection_and_build_error(message: PromiseRejectMessage) {
    if !matches!(PromiseRejectMessage::get_event(&raw const message), PromiseRejectEvent::PromiseRejectWithNoHandler) {
        return;
    }
    *DEFERRED_REJECTIONS_REPORTED.p() = (*DEFERRED_REJECTIONS_REPORTED.p()).wrapping_add(1);
    let isolate = Isolate::get_current();
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    Exception::error(
        String::new_from_utf8_literal_with_type::<9, 9>(isolate, rt::literal(b"rejected\0"), NewStringType::Normal),
        Local::<Value>::new(),
    );
}

/// An API callback that stringifies its argument. Calling it leaves an
/// API callback exit frame on the stack for the stack walk above to summarize.
pub unsafe fn stringify_callback(info: *const FunctionCallbackInfo<Value>) {
    let mut unused = Local::<String>::new();
    // Deliberately ignore failure: the point is that ToString evaluates the
    // deferred module, which throws.
    MaybeLocal::<String>::to_local(
        &Value::to_string(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            Isolate::get_current_context(Isolate::get_current()),
        ),
        &raw mut unused,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestDeferredModuleRejectionInsideApiCallbackTest {
    pub base: TestWithContext,
}

impl ModuleTestDeferredModuleRejectionInsideApiCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(defer_imports = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).js_defer_import_eval, true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        *DEFERRED_REJECTIONS_REPORTED.p() = 0;
        Isolate::set_promise_reject_callback(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(record_rejection_and_build_error),
        );
        // Install the API callback as a global function.
        let tmpl = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(stringify_callback),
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
        check!(Maybe::<bool>::from_just_move(&mut Object::set(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(this as *const TestWithContext)))), TestWithContext::context(this as *const TestWithContext), Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"stringify".as_ptr())), Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const tmpl), TestWithContext::context(this as *const TestWithContext)))))), c"context() ->Global() ->Set(context(), NewString(\"stringify\"), tmpl->GetFunction(context()).ToLocalChecked()) .FromJust()");
        // The dependency throws a primitive, so the rejection value is not already a
        // native Error and the host hook has to fabricate one.
        let dependency_origin = module_origin(
            Local::<Value>::from_local(TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"dependency.js".as_ptr(),
            )),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            dependency_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"throw 123;".as_ptr()),
                &raw const dependency_origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let dependency = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut dependency_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        PersistentBase::<Module>::reset_with_isolate(
            DEFERRED_THROWING_DEPENDENCY.p() as *mut PersistentBase<Module>,
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw const dependency,
        );
        let origin = module_origin(
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"test.js".as_ptr())),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::with_origin(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"import defer * as ns from 'dependency.js';\nglobalThis.threw = false;\ntry { stringify(ns); } catch (e) { globalThis.threw = e; }\n".as_ptr()), &raw const origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const module),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_deferred_throwing_dependency_plain),
                None
            )),
            c"module->InstantiateModule(context(), ResolveDeferredThrowingDependency) .FromJust()"
        );
        {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            check!(
                !Module::evaluate(
                    Local::<Module>::arrow(&raw const module),
                    TestWithContext::context(this as *const TestWithContext)
                )
                .is_empty(),
                c"!module->Evaluate(context()).IsEmpty()"
            );
            check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        }
        // The rejection reached the host hook...
        check_eq!(1, *DEFERRED_REJECTIONS_REPORTED.p(), c"1 == deferred_rejections_reported");
        // ...the deferred module ran and is errored...
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Errored,
            Module::get_status(Local::<Module>::arrow(&raw const dependency)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == dependency->GetStatus()");
        // ...and the exception surfaced to JS through the API callback unchanged.
        let threw = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"threw".as_ptr())),
        ));
        check!(Value::is_number(Local::<Value>::arrow(&raw const threw)), c"threw->IsNumber()");
        let _cmp = cmp_eq_impl_f64(123, Number::value(Local::<Number>::arrow(&threw.as_number())));
        rt::check!(_cmp, v8_fatal, c"123 == threw.As<v8::Number>()->Value()");
        PersistentBase::<Module>::reset(DEFERRED_THROWING_DEPENDENCY.p() as *mut PersistentBase<Module>);
        Isolate::set_promise_reject_callback(TestWithIsolate::isolate(this as *const TestWithIsolate), None);
    }
}

pub static MODULE_TEST_DEFERRED_MODULE_REJECTION_INSIDE_API_CALLBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_deferred_module_rejection_inside_api_callback_test_test_info() {
    *MODULE_TEST_DEFERRED_MODULE_REJECTION_INSIDE_API_CALLBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DeferredModuleRejectionInsideApiCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1974,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1974,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".as_ptr(),
                1974,
            ),
            UniquePtrModuleTestDeferredModuleRejectionInsideApiCallbackTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ModuleTestDeferredModuleRejectionInsideApiCallbackTest>,
                    UniquePtrModuleTestDeferredModuleRejectionInsideApiCallbackTest,
                >(TestFactoryImpl::<
                    ModuleTestDeferredModuleRejectionInsideApiCallbackTest,
                >::new_module_test_deferred_module_rejection_inside_api_callback_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ModuleTestDeferredModuleRejectionInsideApiCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(MODULE_TEST_DEFERRED_MODULE_REJECTION_INSIDE_API_CALLBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestDeferredModuleRejectionInsideApiCallbackTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestDeferredModuleRejectionInsideApiCallbackTest),
    pub delete: unsafe fn(*mut ModuleTestDeferredModuleRejectionInsideApiCallbackTest),
    pub set_up: unsafe fn(*mut ModuleTestDeferredModuleRejectionInsideApiCallbackTest),
    pub tear_down: unsafe fn(*mut ModuleTestDeferredModuleRejectionInsideApiCallbackTest),
    pub test_body: unsafe fn(*mut ModuleTestDeferredModuleRejectionInsideApiCallbackTest),
    pub setup:
        unsafe fn(*mut ModuleTestDeferredModuleRejectionInsideApiCallbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_DEFERRED_MODULE_REJECTION_INSIDE_API_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestDeferredModuleRejectionInsideApiCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestDeferredModuleRejectionInsideApiCallbackTestVtable {
        destroy: ModuleTestDeferredModuleRejectionInsideApiCallbackTest::destroy,
        delete: |p0| unsafe {
            ModuleTestDeferredModuleRejectionInsideApiCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestDeferredModuleRejectionInsideApiCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static ERRORED_SYNTHETIC_DEPENDENCY: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_errored_synthetic_dependency() {
    rt::at_exit!(ERRORED_SYNTHETIC_DEPENDENCY.p());
}

pub unsafe fn resolve_errored_synthetic_dependency(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    MaybeLocal::from_local(PersistentBase::<Module>::get(
        ERRORED_SYNTHETIC_DEPENDENCY.p() as *const PersistentBase<Module>,
        Isolate::get_current(),
    ))
}

pub unsafe fn resolve_errored_synthetic_dependency_plain(
    p0: usize,
    p1: usize,
    p2: usize,
    p3: usize,
) -> MaybeLocal<Module> {
    resolve_errored_synthetic_dependency(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub static SYNTHETIC_UNHANDLED_REJECTIONS: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn count_synthetic_unhandled_rejections(message: PromiseRejectMessage) {
    if matches!(PromiseRejectMessage::get_event(&raw const message), PromiseRejectEvent::PromiseRejectWithNoHandler) {
        *SYNTHETIC_UNHANDLED_REJECTIONS.p() = (*SYNTHETIC_UNHANDLED_REJECTIONS.p()).wrapping_add(1);
    } else if matches!(
        PromiseRejectMessage::get_event(&raw const message),
        PromiseRejectEvent::PromiseHandlerAddedAfterReject
    ) {
        *SYNTHETIC_UNHANDLED_REJECTIONS.p() = (*SYNTHETIC_UNHANDLED_REJECTIONS.p()).wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestErroredSyntheticModuleDependencyTest {
    pub base: TestWithContext,
}

impl ModuleTestErroredSyntheticModuleDependencyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(defer_imports = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).js_defer_import_eval, true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        *SYNTHETIC_UNHANDLED_REJECTIONS.p() = 0;
        Isolate::set_promise_reject_callback(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(count_synthetic_unhandled_rejections),
        );
        let mut export_name = TestWithIsolate::new_string(this as *mut TestWithIsolate, c"x".as_ptr());
        let synthetic = Module::create_synthetic_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, c"errored_synthetic".as_ptr()),
            &span::<Local<String>, *const Local<String>>::with_first_ptr(&raw mut export_name, 1),
            Some(|context: usize, module: usize| -> MaybeLocal<Promise> {
                let context: Local<Context> = rt::same_bytes(context);
                let module: Local<Module> = rt::same_bytes(module);
                let isolate = Isolate::get_current();
                // Re-entrantly evaluating a Evaluating synthetic module via its
                // deferred namespace must fail ready_for_sync_execution with a type_error.
                {
                    rt::object!(reentrant_catch = TryCatch::construct(isolate));
                    let deferred_ns = Module::get_module_namespace(
                        Local::<Module>::arrow(&raw const module),
                        ModuleImportPhase::Defer,
                    )
                    .as_();
                    check!(
                        Object::get(
                            Local::<Object>::arrow(&raw const deferred_ns),
                            context,
                            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<2, 2>(
                                isolate,
                                rt::literal(b"x\0"),
                                NewStringType::Normal
                            ))
                        )
                        .is_empty(),
                        c"deferred_ns ->Get(context, String::NewFromUtf8Literal(isolate, \"x\")) .IsEmpty()"
                    );
                    check!(TryCatch::has_caught(reentrant_catch), c"reentrant_catch.HasCaught()");
                }
                Isolate::throw_exception(
                    isolate,
                    Exception::error(
                        String::new_from_utf8_literal_with_type::<21, 21>(
                            isolate,
                            rt::literal(b"synthetic eval error\0"),
                            NewStringType::Normal,
                        ),
                        Local::<Value>::new(),
                    ),
                );
                MaybeLocal::<Promise>::new()
            }),
            Local::<Data>::new(),
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module(
                Local::<Module>::arrow(&raw const synthetic),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            )),
            c"synthetic ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            check!(
                Module::evaluate(
                    Local::<Module>::arrow(&raw const synthetic),
                    TestWithContext::context(this as *const TestWithContext)
                )
                .is_empty(),
                c"synthetic->Evaluate(context()).IsEmpty()"
            );
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Errored,
            Module::get_status(Local::<Module>::arrow(&raw const synthetic)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == synthetic->GetStatus()");
        check_eq!(0, *SYNTHETIC_UNHANDLED_REJECTIONS.p(), c"0 == synthetic_unhandled_rejections");
        PersistentBase::<Module>::reset_with_isolate(
            ERRORED_SYNTHETIC_DEPENDENCY.p() as *mut PersistentBase<Module>,
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw const synthetic,
        );
        let origin = module_origin(
            Local::<Value>::from_local(TestWithIsolate::new_string(
                this as *mut TestWithIsolate,
                c"importer.js".as_ptr(),
            )),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(this as *mut TestWithIsolate, c"import 'errored_synthetic';\n".as_ptr()),
                &raw const origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let importer = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const importer),
                TestWithContext::context(this as *const TestWithContext),
                Some(resolve_errored_synthetic_dependency_plain),
                None
            )),
            c"importer->InstantiateModule(context(), ResolveErroredSyntheticDependency) .FromJust()"
        );
        let eval_result =
            Local::<Value>::from_local_promise(MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
                Local::<Module>::arrow(&raw const importer),
                TestWithContext::context(this as *const TestWithContext),
            )));
        let promise = eval_result.as_promise();
        let _cmp = cmp_eq_impl_module_status(
            ModuleStatus::Errored,
            Module::get_status(Local::<Module>::arrow(&raw const importer)),
        );
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == importer->GetStatus()");
        let _cmp = cmp_eq_impl_promise_state(
            PromiseState::Rejected,
            Promise::state(Local::<Promise>::arrow(&raw const promise)),
        );
        rt::check!(_cmp, v8_fatal, c"Promise::kRejected == promise->State()");
        let _cmp = cmp_eq_impl_value(
            &Module::get_exception(Local::<Module>::arrow(&raw const synthetic)),
            &Module::get_exception(Local::<Module>::arrow(&raw const importer)),
        );
        rt::check!(_cmp, v8_fatal, c"synthetic->GetException() == importer->GetException()");
        // Only the outer importer's top-level capability remains unhandled;
        // evaluate_module_sync marks the synthetic module's capability as handled when
        // converting its rejection into a throw.
        check_eq!(1, *SYNTHETIC_UNHANDLED_REJECTIONS.p(), c"1 == synthetic_unhandled_rejections");
        // Re-evaluating the errored synthetic module returns the cached capability
        // without materializing a second rejected promise.
        let synthetic_promise = MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const synthetic),
            TestWithContext::context(this as *const TestWithContext),
        ))
        .as__2();
        let _cmp = cmp_eq_impl_promise_state(
            PromiseState::Rejected,
            Promise::state(Local::<Promise>::arrow(&raw const synthetic_promise)),
        );
        rt::check!(_cmp, v8_fatal, c"Promise::kRejected == synthetic_promise->State()");
        let _cmp = cmp_eq_impl_value(
            &Module::get_exception(Local::<Module>::arrow(&raw const synthetic)),
            &Promise::result(Local::<Promise>::arrow(&raw const synthetic_promise)),
        );
        rt::check!(_cmp, v8_fatal, c"synthetic->GetException() == synthetic_promise->Result()");
        check_eq!(1, *SYNTHETIC_UNHANDLED_REJECTIONS.p(), c"1 == synthetic_unhandled_rejections");
        PersistentBase::<Module>::reset(ERRORED_SYNTHETIC_DEPENDENCY.p() as *mut PersistentBase<Module>);
        Isolate::set_promise_reject_callback(TestWithIsolate::isolate(this as *const TestWithIsolate), None);
    }
}

pub static MODULE_TEST_ERRORED_SYNTHETIC_MODULE_DEPENDENCY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_module_test_errored_synthetic_module_dependency_test_test_info() {
    *MODULE_TEST_ERRORED_SYNTHETIC_MODULE_DEPENDENCY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ModuleTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ErroredSyntheticModuleDependency".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2048)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 2048), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".as_ptr(), 2048), UniquePtrModuleTestErroredSyntheticModuleDependencyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ModuleTestErroredSyntheticModuleDependencyTest>, UniquePtrModuleTestErroredSyntheticModuleDependencyTest>(TestFactoryImpl::<ModuleTestErroredSyntheticModuleDependencyTest>::new_module_test_errored_synthetic_module_dependency_test())).0) as *mut TestFactoryBase)
    };
}

impl ModuleTestErroredSyntheticModuleDependencyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(MODULE_TEST_ERRORED_SYNTHETIC_MODULE_DEPENDENCY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestErroredSyntheticModuleDependencyTestVtable {
    pub destroy: unsafe fn(*mut ModuleTestErroredSyntheticModuleDependencyTest),
    pub delete: unsafe fn(*mut ModuleTestErroredSyntheticModuleDependencyTest),
    pub set_up: unsafe fn(*mut ModuleTestErroredSyntheticModuleDependencyTest),
    pub tear_down: unsafe fn(*mut ModuleTestErroredSyntheticModuleDependencyTest),
    pub test_body: unsafe fn(*mut ModuleTestErroredSyntheticModuleDependencyTest),
    pub setup: unsafe fn(*mut ModuleTestErroredSyntheticModuleDependencyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_TEST_ERRORED_SYNTHETIC_MODULE_DEPENDENCY_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleTestErroredSyntheticModuleDependencyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleTestErroredSyntheticModuleDependencyTestVtable {
        destroy: ModuleTestErroredSyntheticModuleDependencyTest::destroy,
        delete: |p0| unsafe {
            ModuleTestErroredSyntheticModuleDependencyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleTestErroredSyntheticModuleDependencyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
