// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/modules-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value, null, true_, undefined};
use crate::include::v8_promise::{Promise, PromiseRejectEvent, PromiseRejectMessage, PromiseResolver, PromiseState};
use crate::include::v8_script::{Module, ModuleStatus, NoCacheReason, ScriptCompiler, ScriptCompilerSource};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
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
use crate::lib::string::{add_str, add_string, string};
use crate::lib::vector::VectorModuleGlobal;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_eq_5, check_le, cmp_eq_impl_local, cmp_eq_impl_local_2, unreachable,
    v8_fatal,
};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_value;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn module_origin(resource_name: Local<Value>, isolate: Ptr<Isolate>) -> ScriptOrigin {
    rt::local!(
        origin =
            ScriptOrigin::construct(resource_name, 0, 0, false, -1, Local::new(), false, false, true, Local::new())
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
    check_eq!(0, import_attributes.length(), c"0 == import_attributes->Length()");
    let isolate = Isolate::get_current();
    if specifier.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"./dep1.js".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        MaybeLocal::from_local(DEP1_GLOBAL.p().get(isolate))
    } else if specifier.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"./dep2.js".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        MaybeLocal::from_local(DEP2_GLOBAL.p().get(isolate))
    } else {
        isolate.throw_exception(Local::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, c"boom".p(), NewStringType::Normal, -1)).to_local_checked(),
        ));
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

rt::derives!(ModuleTestModuleInstantiationFailures1Test, base: TestWithContext);

impl ModuleTestModuleInstantiationFailures1Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let mut module: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(self, c"import './foo.js';\nexport {} from './bar.js';".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = module.get_module_requests();
            check_eq!(2, module_requests.length(), c"2 == module_requests->Length()");
            check!(module_requests.get(0).is_module_request(), c"module_requests->Get(0)->IsModuleRequest()");
            let module_request_0 = module_requests.get(0).as_module_request();
            check!(
                TestWithIsolate::new_string(self, c"./foo.js".p())
                    .strict_equals(Local::from_local(module_request_0.get_specifier())),
                c"NewString(\"./foo.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let mut offset = module_request_0.get_source_offset();
            check_eq!(7, offset, c"7 == offset");
            let mut loc = module.source_offset_to_location(offset);
            check_eq!(0, loc.get_line_number(), c"0 == loc.GetLineNumber()");
            check_eq!(7, loc.get_column_number(), c"7 == loc.GetColumnNumber()");
            check_eq!(
                0,
                module_request_0.get_import_attributes().length(),
                c"0 == module_request_0->GetImportAttributes()->Length()"
            );
            check!(module_requests.get(1).is_module_request(), c"module_requests->Get(1)->IsModuleRequest()");
            let module_request_1 = module_requests.get(1).as_module_request();
            check!(
                TestWithIsolate::new_string(self, c"./bar.js".p())
                    .strict_equals(Local::from_local(module_request_1.get_specifier())),
                c"NewString(\"./bar.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
            offset = module_request_1.get_source_offset();
            check_eq!(34, offset, c"34 == offset");
            loc = module.source_offset_to_location(offset);
            check_eq!(1, loc.get_line_number(), c"1 == loc.GetLineNumber()");
            check_eq!(15, loc.get_column_number(), c"15 == loc.GetColumnNumber()");
            check_eq!(
                0,
                module_request_1.get_import_attributes().length(),
                c"0 == module_request_1->GetImportAttributes()->Length()"
            );
        }
        // Instantiation should fail.
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(
                module.instantiate_module_2(self.context(), Some(resolve_callback_plain), None).is_nothing(),
                c"module->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(inner_try_catch.has_caught(), c"inner_try_catch.HasCaught()");
            check!(
                inner_try_catch
                    .exception()
                    .strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        }
        // Start over again...
        {
            let source_text = TestWithIsolate::new_string(self, c"import './dep1.js';\nexport {} from './bar.js';".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
        }
        // dep1.js
        {
            let source_text = TestWithIsolate::new_string(self, Ptr::new(rt::EMPTY.as_ptr()));
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"dep1.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let dep1 = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            DEP1_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), dep1.p());
        }
        // Instantiation should fail because a sub-module fails to resolve.
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(
                module.instantiate_module_2(self.context(), Some(resolve_callback_plain), None).is_nothing(),
                c"module->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(inner_try_catch.has_caught(), c"inner_try_catch.HasCaught()");
            check!(
                inner_try_catch
                    .exception()
                    .strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        }
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        DEP1_GLOBAL.p().reset();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleInstantiationFailures1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 65)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 65), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 65), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleInstantiationFailures1Test>(TestFactoryImpl::<ModuleTestModuleInstantiationFailures1Test>::new_module_test_module_instantiation_failures1_test())).0).release().cast())
    };
}

impl ModuleTestModuleInstantiationFailures1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_INSTANTIATION_FAILURES1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleInstantiationFailures1TestVtable {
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
    if specifier.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"./foo.js".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        check_eq!(0, import_attributes.length(), c"0 == import_attributes->Length()");
        MaybeLocal::from_local(FOO_MODULE_GLOBAL.p().get(isolate))
    } else if specifier.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"./bar.js".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        check_eq!(3, import_attributes.length(), c"3 == import_attributes->Length()");
        let attribute_key = import_attributes.get(0).as_value().as_string();
        check!(
            Ptr::to(&mut String::new_from_utf8(isolate, c"a".p(), NewStringType::Normal, -1))
                .to_local_checked()
                .strict_equals(Local::from_local(attribute_key)),
            c"String::NewFromUtf8(isolate, \"a\") .ToLocalChecked() ->StrictEquals(attribute_key)"
        );
        let attribute_value = import_attributes.get(1).as_value().as_string();
        check!(
            Ptr::to(&mut String::new_from_utf8(isolate, c"b".p(), NewStringType::Normal, -1))
                .to_local_checked()
                .strict_equals(Local::from_local(attribute_value)),
            c"String::NewFromUtf8(isolate, \"b\") .ToLocalChecked() ->StrictEquals(attribute_value)"
        );
        let attribute_source_offset_object = import_attributes.get(2);
        let attribute_source_offset_int32 =
            Ptr::to(&mut attribute_source_offset_object.as_value().to_int32(context)).to_local_checked();
        let attribute_source_offset = attribute_source_offset_int32.value();
        check_eq!(61, attribute_source_offset, c"61 == attribute_source_offset");
        let loc = referrer.source_offset_to_location(attribute_source_offset);
        check_eq!(1, loc.get_line_number(), c"1 == loc.GetLineNumber()");
        check_eq!(33, loc.get_column_number(), c"33 == loc.GetColumnNumber()");
        MaybeLocal::from_local(BAR_MODULE_GLOBAL.p().get(isolate))
    } else {
        isolate.throw_exception(Local::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, c"boom".p(), NewStringType::Normal, -1)).to_local_checked(),
        ));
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

rt::derives!(ModuleTestModuleInstantiationWithImportAttributesTest, base: TestWithContext);

impl ModuleTestModuleInstantiationWithImportAttributesTest {
    pub unsafe fn test_body(&self) {
        let prev_import_attributes = V8_FLAGS.harmony_import_attributes.to_value();
        V8_FLAGS.harmony_import_attributes.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let module: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(
                self,
                c"import './foo.js' with { };\nexport {} from './bar.js' with { a: 'b' };".p(),
            );
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = module.get_module_requests();
            check_eq!(2, module_requests.length(), c"2 == module_requests->Length()");
            let module_request_0 = module_requests.get(0).as_module_request();
            check!(
                TestWithIsolate::new_string(self, c"./foo.js".p())
                    .strict_equals(Local::from_local(module_request_0.get_specifier())),
                c"NewString(\"./foo.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let mut offset = module_request_0.get_source_offset();
            check_eq!(7, offset, c"7 == offset");
            let mut loc = module.source_offset_to_location(offset);
            check_eq!(0, loc.get_line_number(), c"0 == loc.GetLineNumber()");
            check_eq!(7, loc.get_column_number(), c"7 == loc.GetColumnNumber()");
            check_eq!(
                0,
                module_request_0.get_import_attributes().length(),
                c"0 == module_request_0->GetImportAttributes()->Length()"
            );
            let module_request_1 = module_requests.get(1).as_module_request();
            check!(
                TestWithIsolate::new_string(self, c"./bar.js".p())
                    .strict_equals(Local::from_local(module_request_1.get_specifier())),
                c"NewString(\"./bar.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
            offset = module_request_1.get_source_offset();
            check_eq!(43, offset, c"43 == offset");
            loc = module.source_offset_to_location(offset);
            check_eq!(1, loc.get_line_number(), c"1 == loc.GetLineNumber()");
            check_eq!(15, loc.get_column_number(), c"15 == loc.GetColumnNumber()");
            let import_attributes_1 = module_request_1.get_import_attributes();
            check_eq!(3, import_attributes_1.length(), c"3 == import_attributes_1->Length()");
            let attribute_key = import_attributes_1.get(0).as_string();
            check!(
                TestWithIsolate::new_string(self, c"a".p()).strict_equals(Local::from_local(attribute_key)),
                c"NewString(\"a\")->StrictEquals(attribute_key)"
            );
            let attribute_value = import_attributes_1.get(1).as_string();
            check!(
                TestWithIsolate::new_string(self, c"b".p()).strict_equals(Local::from_local(attribute_value)),
                c"NewString(\"b\")->StrictEquals(attribute_value)"
            );
            let attribute_source_offset = import_attributes_1.get(2).as_int32().value();
            check_eq!(61, attribute_source_offset, c"61 == attribute_source_offset");
            loc = module.source_offset_to_location(attribute_source_offset);
            check_eq!(1, loc.get_line_number(), c"1 == loc.GetLineNumber()");
            check_eq!(33, loc.get_column_number(), c"33 == loc.GetColumnNumber()");
        }
        // foo.js
        {
            let source_text = TestWithIsolate::new_string(self, c"Object.expando = 40".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"foo.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let foo_module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            FOO_MODULE_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), foo_module.p());
        }
        // bar.js
        {
            let source_text = TestWithIsolate::new_string(self, c"Object.expando += 2".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"bar.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let bar_module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            BAR_MODULE_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), bar_module.p());
        }
        check!(
            Ptr::to(&mut module.instantiate_module_2(
                self.context(),
                Some(resolve_callback_with_import_attributes_plain),
                None
            ))
            .from_just_move(),
            c"module->InstantiateModule(context(), ResolveCallbackWithImportAttributes) .FromJust()"
        );
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        let result = MaybeLocal::from_maybe_local(module.evaluate(self.context()));
        check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
        let promise = Local::<Promise>::cast(result.to_local_checked());
        check_eq_2!(promise.state(), c"promise->State() == v8::Promise::kFulfilled");
        check!(promise.result().is_undefined(), c"promise->Result()->IsUndefined()");
        // TODO(v8:12781): One is_int32 matcher be added in
        // gmock-support.h, we could use is_int32 to replace
        // this.
        let res = TestWithIsolate::run_js(self, c"Object.expando".p());
        check!(res.is_int32(), c"res->IsInt32()");
        check_eq!(
            42,
            Ptr::to(&mut res.int32_value(self.context())).from_just_move(),
            c"42 == res->Int32Value(context()).FromJust()"
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        V8_FLAGS.harmony_import_attributes.set(prev_import_attributes);
        FOO_MODULE_GLOBAL.p().reset();
        BAR_MODULE_GLOBAL.p().reset();
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_WITH_IMPORT_ATTRIBUTES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_with_import_attributes_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_WITH_IMPORT_ATTRIBUTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleInstantiationWithImportAttributes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 191)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 191), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleInstantiationWithImportAttributesTest>(TestFactoryImpl::<ModuleTestModuleInstantiationWithImportAttributesTest>::new_module_test_module_instantiation_with_import_attributes_test())).0).release().cast())
    };
}

impl ModuleTestModuleInstantiationWithImportAttributesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_INSTANTIATION_WITH_IMPORT_ATTRIBUTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleInstantiationWithImportAttributesTestVtable {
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
pub struct ModuleTestModuleInstantiationFailures2Test {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestModuleInstantiationFailures2Test, base: TestWithContext);

impl ModuleTestModuleInstantiationFailures2Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        // root1.js
        let root: Local<Module> = {
            let source_text = TestWithIsolate::new_string(self, c"import './dep1.js'; import './dep2.js'".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"root1.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked()
        };
        // dep1.js
        let dep1: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(self, c"export let x = 42".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"dep1.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            dep1 = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            DEP1_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), dep1.p());
        }
        // dep2.js
        let mut dep2: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(self, c"import {foo} from './dep3.js'".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"dep2.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            dep2 = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            DEP2_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), dep2.p());
        }
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(
                root.instantiate_module_2(self.context(), Some(resolve_callback_plain), None).is_nothing(),
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(inner_try_catch.has_caught(), c"inner_try_catch.HasCaught()");
            check!(
                inner_try_catch
                    .exception()
                    .strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            check_eq!(root.get_status(), c"Module::kUninstantiated == root->GetStatus()");
            check_eq!(dep1.get_status(), c"Module::kUninstantiated == dep1->GetStatus()");
            check_eq!(dep2.get_status(), c"Module::kUninstantiated == dep2->GetStatus()");
        }
        // Change dep2.js
        {
            let source_text = TestWithIsolate::new_string(self, c"import {foo} from './dep2.js'".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"dep2.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            dep2 = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            DEP2_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), dep2.p());
        }
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(
                root.instantiate_module_2(self.context(), Some(resolve_callback_plain), None).is_nothing(),
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(inner_try_catch.has_caught(), c"inner_try_catch.HasCaught()");
            check!(
                !inner_try_catch
                    .exception()
                    .strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"!inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            check_eq!(root.get_status(), c"Module::kUninstantiated == root->GetStatus()");
            check_eq_3!(dep1.get_status(), c"Module::kInstantiated == dep1->GetStatus()");
            check_eq!(dep2.get_status(), c"Module::kUninstantiated == dep2->GetStatus()");
        }
        // Change dep2.js again
        {
            let source_text = TestWithIsolate::new_string(self, c"import {foo} from './dep3.js'".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"dep2.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            dep2 = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            DEP2_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), dep2.p());
        }
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(
                root.instantiate_module_2(self.context(), Some(resolve_callback_plain), None).is_nothing(),
                c"root->InstantiateModule(context(), ResolveCallback).IsNothing()"
            );
            check!(inner_try_catch.has_caught(), c"inner_try_catch.HasCaught()");
            check!(
                inner_try_catch
                    .exception()
                    .strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"inner_try_catch.Exception()->StrictEquals(NewString(\"boom\"))"
            );
            check_eq!(root.get_status(), c"Module::kUninstantiated == root->GetStatus()");
            check_eq_3!(dep1.get_status(), c"Module::kInstantiated == dep1->GetStatus()");
            check_eq!(dep2.get_status(), c"Module::kUninstantiated == dep2->GetStatus()");
        }
        DEP1_GLOBAL.p().reset();
        DEP2_GLOBAL.p().reset();
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_FAILURES2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_failures2_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_FAILURES2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleInstantiationFailures2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 290)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 290), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 290), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleInstantiationFailures2Test>(TestFactoryImpl::<ModuleTestModuleInstantiationFailures2Test>::new_module_test_module_instantiation_failures2_test())).0).release().cast())
    };
}

impl ModuleTestModuleInstantiationFailures2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_INSTANTIATION_FAILURES2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleInstantiationFailures2TestVtable {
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

pub unsafe fn compile_specifier_as_module_resolve_callback(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    check_eq!(0, import_attributes.length(), c"0 == import_attributes->Length()");
    let isolate = Isolate::get_current();
    let origin = module_origin(
        Local::from_local(
            Ptr::to(&mut String::new_from_utf8(isolate, c"module.js".p(), NewStringType::Normal, -1))
                .to_local_checked(),
        ),
        isolate,
    );
    rt::scoped!(
        ScriptCompilerSource,
        source = ScriptCompilerSource::with_origin(specifier, origin.p(), Ptr::null(), Ptr::null())
    );
    MaybeLocal::from_local(
        Ptr::to(&mut ScriptCompiler::compile_module(
            isolate,
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked(),
    )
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

rt::derives!(ModuleTestModuleEvaluationTest, base: TestWithContext);

impl ModuleTestModuleEvaluationTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let source_text =
            TestWithIsolate::new_string(self, c"import 'Object.expando = 5';import 'Object.expando *= 2';".p());
        let origin = module_origin(
            Local::from_local(
                Ptr::to(&mut String::new_from_utf8(
                    TestWithIsolate::isolate(self),
                    c"file.js".p(),
                    NewStringType::Normal,
                    -1,
                ))
                .to_local_checked(),
            ),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Ptr::to(&mut module.instantiate_module_2(
                self.context(),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        let result = MaybeLocal::from_maybe_local(module.evaluate(self.context()));
        check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
        let promise = result.to_local_checked().as_promise();
        check_eq_2!(promise.state(), c"promise->State() == v8::Promise::kFulfilled");
        check!(promise.result().is_undefined(), c"promise->Result()->IsUndefined()");
        // TODO(v8:12781): One is_int32 matcher be added in
        // gmock-support.h, we could use is_int32 to replace
        // this.
        let res = TestWithIsolate::run_js(self, c"Object.expando".p());
        check!(res.is_int32(), c"res->IsInt32()");
        check_eq!(
            10,
            Ptr::to(&mut res.int32_value(self.context())).from_just_move(),
            c"10 == res->Int32Value(context()).FromJust()"
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ModuleEvaluation".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/modules-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    387,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".p(),
                387,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".p(),
                387,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleEvaluationTest>(
                    TestFactoryImpl::<ModuleTestModuleEvaluationTest>::new_module_test_module_evaluation_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ModuleTestModuleEvaluationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MODULE_TEST_MODULE_EVALUATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: ModuleTestModuleEvaluationTestVtable {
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
pub struct ModuleTestModuleEvaluationError1Test {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestModuleEvaluationError1Test, base: TestWithContext);

impl ModuleTestModuleEvaluationError1Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let source_text = TestWithIsolate::new_string(self, c"Object.x = (Object.x || 0) + 1; throw 'boom';".p());
        let origin = module_origin(
            Local::from_local(
                Ptr::to(&mut String::new_from_utf8(
                    TestWithIsolate::isolate(self),
                    c"file.js".p(),
                    NewStringType::Normal,
                    -1,
                ))
                .to_local_checked(),
            ),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Ptr::to(&mut module.instantiate_module_2(
                self.context(),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            let result = MaybeLocal::from_maybe_local(module.evaluate(self.context()));
            let _cmp = matches!(module.get_status(), ModuleStatus::Errored);
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
            let exception = module.get_exception();
            check!(
                exception.strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(v8:12781): One is_int32 matcher be added in
            // gmock-support.h, we could use is_int32 to replace
            // this.
            let res = TestWithIsolate::run_js(self, c"Object.x".p());
            check!(res.is_int32(), c"res->IsInt32()");
            check_eq!(
                1,
                Ptr::to(&mut res.int32_value(self.context())).from_just_move(),
                c"1 == res->Int32Value(context()).FromJust()"
            );
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            check!(!inner_try_catch.has_caught(), c"!inner_try_catch.HasCaught()");
            let promise = result.to_local_checked().as_promise();
            let _cmp = matches!(promise.state(), PromiseState::Rejected);
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = cmp_eq_impl_value(Ptr::to(&mut promise.result()), Ptr::to(&mut module.get_exception()));
            rt::check!(_cmp, v8_fatal, c"promise->Result() == module->GetException()");
        }
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            let result = MaybeLocal::from_maybe_local(module.evaluate(self.context()));
            let _cmp = matches!(module.get_status(), ModuleStatus::Errored);
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
            let exception = module.get_exception();
            check!(
                exception.strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(v8:12781): One is_int32 matcher be added in
            // gmock-support.h, we could use is_int32 to replace
            // this.
            let res = TestWithIsolate::run_js(self, c"Object.x".p());
            check!(res.is_int32(), c"res->IsInt32()");
            check_eq!(
                1,
                Ptr::to(&mut res.int32_value(self.context())).from_just_move(),
                c"1 == res->Int32Value(context()).FromJust()"
            );
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            check!(!inner_try_catch.has_caught(), c"!inner_try_catch.HasCaught()");
            let promise = result.to_local_checked().as_promise();
            let _cmp = matches!(promise.state(), PromiseState::Rejected);
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = cmp_eq_impl_value(Ptr::to(&mut promise.result()), Ptr::to(&mut module.get_exception()));
            rt::check!(_cmp, v8_fatal, c"promise->Result() == module->GetException()");
        }
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_ERROR1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_error1_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_ERROR1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleEvaluationError1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 423)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 423), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 423), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleEvaluationError1Test>(TestFactoryImpl::<ModuleTestModuleEvaluationError1Test>::new_module_test_module_evaluation_error1_test())).0).release().cast())
    };
}

impl ModuleTestModuleEvaluationError1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MODULE_TEST_MODULE_EVALUATION_ERROR1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleEvaluationError1TestVtable {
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
    check_eq!(0, import_attributes.length(), c"0 == import_attributes->Length()");
    let isolate = Isolate::get_current();
    if specifier.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"./failure.js".p(), NewStringType::Normal, -1)).to_local_checked(),
    )) {
        MaybeLocal::from_local(FAILURE_MODULE_GLOBAL.p().get(isolate))
    } else {
        check!(
            specifier.strict_equals(Local::from_local(
                Ptr::to(&mut String::new_from_utf8(isolate, c"./dependent.js".p(), NewStringType::Normal, -1))
                    .to_local_checked()
            )),
            c"specifier->StrictEquals( String::NewFromUtf8(isolate, \"./dependent.js\").ToLocalChecked())"
        );
        MaybeLocal::from_local(DEPENDENT_MODULE_GLOBAL.p().get(isolate))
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

rt::derives!(ModuleTestModuleEvaluationError2Test, base: TestWithContext);

impl ModuleTestModuleEvaluationError2Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let failure_text = TestWithIsolate::new_string(self, c"throw 'boom';".p());
        let failure_origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"failure.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            failure_source =
                ScriptCompilerSource::with_origin(failure_text, failure_origin.p(), Ptr::null(), Ptr::null())
        );
        let failure_module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            failure_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        FAILURE_MODULE_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), failure_module.p());
        check_eq!(failure_module.get_status(), c"Module::kUninstantiated == failure_module->GetStatus()");
        check!(
            Ptr::to(&mut failure_module.instantiate_module_2(
                self.context(),
                Some(resolve_callback_for_module_evaluation_error2_plain),
                None
            ))
            .from_just_move(),
            c"failure_module ->InstantiateModule(context(), ResolveCallbackForModuleEvaluationError2) .FromJust()"
        );
        check_eq_3!(failure_module.get_status(), c"Module::kInstantiated == failure_module->GetStatus()");
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            let result = MaybeLocal::from_maybe_local(failure_module.evaluate(self.context()));
            let _cmp = matches!(failure_module.get_status(), ModuleStatus::Errored);
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == failure_module->GetStatus()");
            let exception = failure_module.get_exception();
            check!(
                exception.strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            check!(!inner_try_catch.has_caught(), c"!inner_try_catch.HasCaught()");
            let promise = result.to_local_checked().as_promise();
            let _cmp = matches!(promise.state(), PromiseState::Rejected);
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = cmp_eq_impl_value(Ptr::to(&mut promise.result()), Ptr::to(&mut failure_module.get_exception()));
            rt::check!(_cmp, v8_fatal, c"promise->Result() == failure_module->GetException()");
        }
        let dependent_text = TestWithIsolate::new_string(self, c"import './failure.js'; export const c = 123;".p());
        let dependent_origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"dependent.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            dependent_source =
                ScriptCompilerSource::with_origin(dependent_text, dependent_origin.p(), Ptr::null(), Ptr::null())
        );
        let dependent_module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            dependent_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        DEPENDENT_MODULE_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), dependent_module.p());
        check_eq!(dependent_module.get_status(), c"Module::kUninstantiated == dependent_module->GetStatus()");
        check!(
            Ptr::to(&mut dependent_module.instantiate_module_2(
                self.context(),
                Some(resolve_callback_for_module_evaluation_error2_plain),
                None
            ))
            .from_just_move(),
            c"dependent_module ->InstantiateModule(context(), ResolveCallbackForModuleEvaluationError2) .FromJust()"
        );
        check_eq_3!(dependent_module.get_status(), c"Module::kInstantiated == dependent_module->GetStatus()");
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            let result = MaybeLocal::from_maybe_local(dependent_module.evaluate(self.context()));
            let _cmp = matches!(dependent_module.get_status(), ModuleStatus::Errored);
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == dependent_module->GetStatus()");
            let exception = dependent_module.get_exception();
            check!(
                exception.strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"exception->StrictEquals(NewString(\"boom\"))"
            );
            let _cmp = cmp_eq_impl_value(exception.p(), Ptr::to(&mut failure_module.get_exception()));
            rt::check!(_cmp, v8_fatal, c"exception == failure_module->GetException()");
            // With top level await, we do not throw and errored evaluation returns
            // a rejected promise with the exception.
            check!(!inner_try_catch.has_caught(), c"!inner_try_catch.HasCaught()");
            let promise = result.to_local_checked().as_promise();
            let _cmp = matches!(promise.state(), PromiseState::Rejected);
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            let _cmp = cmp_eq_impl_value(Ptr::to(&mut promise.result()), Ptr::to(&mut failure_module.get_exception()));
            rt::check!(_cmp, v8_fatal, c"promise->Result() == failure_module->GetException()");
            check!(
                failure_module
                    .get_exception()
                    .strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"failure_module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
        }
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        FAILURE_MODULE_GLOBAL.p().reset();
        DEPENDENT_MODULE_GLOBAL.p().reset();
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_ERROR2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_error2_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_ERROR2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleEvaluationError2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 507)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 507), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 507), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleEvaluationError2Test>(TestFactoryImpl::<ModuleTestModuleEvaluationError2Test>::new_module_test_module_evaluation_error2_test())).0).release().cast())
    };
}

impl ModuleTestModuleEvaluationError2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MODULE_TEST_MODULE_EVALUATION_ERROR2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleEvaluationError2TestVtable {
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
pub struct ModuleTestModuleEvaluationCompletion1Test {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestModuleEvaluationCompletion1Test, base: TestWithContext);

impl ModuleTestModuleEvaluationCompletion1Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let mut sources: [Ptr<i8>; 17] = [
            Ptr::new(rt::EMPTY.as_ptr()),
            c"var a = 1".p(),
            c"import '42'".p(),
            c"export * from '42'".p(),
            c"export {} from '42'".p(),
            c"export {}".p(),
            c"var a = 1; export {a}".p(),
            c"export function foo() {}".p(),
            c"export class C extends null {}".p(),
            c"export let a = 1".p(),
            c"export default 1".p(),
            c"export default function foo() {}".p(),
            c"export default function () {}".p(),
            c"export default (function () {})".p(),
            c"export default class C extends null {}".p(),
            c"export default (class C extends null {})".p(),
            c"for (var i = 0; i < 5; ++i) {}".p(),
        ];
        for src in rt::values_in(sources.p()) {
            let source_text = TestWithIsolate::new_string(self, src);
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Ptr::to(&mut module.instantiate_module_2(
                    self.context(),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                ))
                .from_just_move(),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
            // Evaluate twice.
            let result_1 =
                Local::<Value>::from_local_promise(Ptr::to(&mut module.evaluate(self.context())).to_local_checked());
            check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
            let result_2 =
                Local::<Value>::from_local_promise(Ptr::to(&mut module.evaluate(self.context())).to_local_checked());
            check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
            let promise = result_1.as_promise();
            check_eq_2!(promise.state(), c"promise->State() == v8::Promise::kFulfilled");
            check!(promise.result().is_undefined(), c"promise->Result()->IsUndefined()");
            // Second evaluation should return the same promise.
            let promise_too = result_2.as_promise();
            let _cmp = cmp_eq_impl_local(promise.p(), promise_too.p());
            rt::check!(_cmp, v8_fatal, c"promise == promise_too");
            check_eq_2!(promise_too.state(), c"promise_too->State() == v8::Promise::kFulfilled");
            check!(promise_too.result().is_undefined(), c"promise_too->Result()->IsUndefined()");
        }
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_COMPLETION1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_completion1_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_COMPLETION1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleEvaluationCompletion1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 580)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 580), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 580), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleEvaluationCompletion1Test>(TestFactoryImpl::<ModuleTestModuleEvaluationCompletion1Test>::new_module_test_module_evaluation_completion1_test())).0).release().cast())
    };
}

impl ModuleTestModuleEvaluationCompletion1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_EVALUATION_COMPLETION1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleEvaluationCompletion1TestVtable {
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
pub struct ModuleTestModuleEvaluationCompletion2Test {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestModuleEvaluationCompletion2Test, base: TestWithContext);

impl ModuleTestModuleEvaluationCompletion2Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let mut sources: [Ptr<i8>; 16] = [
            c"'gaga'; ".p(),
            c"'gaga'; var a = 1".p(),
            c"'gaga'; import '42'".p(),
            c"'gaga'; export * from '42'".p(),
            c"'gaga'; export {} from '42'".p(),
            c"'gaga'; export {}".p(),
            c"'gaga'; var a = 1; export {a}".p(),
            c"'gaga'; export function foo() {}".p(),
            c"'gaga'; export class C extends null {}".p(),
            c"'gaga'; export let a = 1".p(),
            c"'gaga'; export default 1".p(),
            c"'gaga'; export default function foo() {}".p(),
            c"'gaga'; export default function () {}".p(),
            c"'gaga'; export default (function () {})".p(),
            c"'gaga'; export default class C extends null {}".p(),
            c"'gaga'; export default (class C extends null {})".p(),
        ];
        for src in rt::values_in(sources.p()) {
            let source_text = TestWithIsolate::new_string(self, src);
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Ptr::to(&mut module.instantiate_module_2(
                    self.context(),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                ))
                .from_just_move(),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
            let result_1 =
                Local::<Value>::from_local_promise(Ptr::to(&mut module.evaluate(self.context())).to_local_checked());
            check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
            let result_2 =
                Local::<Value>::from_local_promise(Ptr::to(&mut module.evaluate(self.context())).to_local_checked());
            check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
            let promise = result_1.as_promise();
            check_eq_2!(promise.state(), c"promise->State() == v8::Promise::kFulfilled");
            check!(promise.result().is_undefined(), c"promise->Result()->IsUndefined()");
            // Second Evaluation should return the same promise.
            let promise_too = result_2.as_promise();
            let _cmp = cmp_eq_impl_local(promise.p(), promise_too.p());
            rt::check!(_cmp, v8_fatal, c"promise == promise_too");
            check_eq_2!(promise_too.state(), c"promise_too->State() == v8::Promise::kFulfilled");
            check!(promise_too.result().is_undefined(), c"promise_too->Result()->IsUndefined()");
        }
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_COMPLETION2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_completion2_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_COMPLETION2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleEvaluationCompletion2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 636)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 636), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 636), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleEvaluationCompletion2Test>(TestFactoryImpl::<ModuleTestModuleEvaluationCompletion2Test>::new_module_test_module_evaluation_completion2_test())).0).release().cast())
    };
}

impl ModuleTestModuleEvaluationCompletion2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_EVALUATION_COMPLETION2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleEvaluationCompletion2TestVtable {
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
pub struct ModuleTestModuleNamespaceTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestModuleNamespaceTest, base: TestWithContext);

impl ModuleTestModuleNamespaceTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let reference_error =
            Ptr::to(&mut TestWithIsolate::run_js(self, c"ReferenceError".p()).to_object(self.context()))
                .to_local_checked();
        let source_text = TestWithIsolate::new_string(self, c"import {a, b} from 'export var a = 1; export let b = 2';export function geta() {return a};export function getb() {return b};export let radio = 3;export var gaga = 4;".p());
        let origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        check!(
            Ptr::to(&mut module.instantiate_module_2(
                self.context(),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        let ns = module.get_module_namespace(ModuleImportPhase::Evaluation);
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        let nsobj = Ptr::to(&mut ns.to_object(self.context())).to_local_checked();
        let _cmp = cmp_eq_impl_local_2(
            Ptr::to(
                &mut Ptr::to(&mut nsobj.get_creation_context_with_isolate(TestWithIsolate::isolate(self)))
                    .to_local_checked(),
            ),
            Ptr::to(&mut self.context()),
        );
        rt::check!(_cmp, v8_fatal, c"nsobj->GetCreationContext(isolate()).ToLocalChecked() == context()");
        // a, b
        check!(
            Ptr::to(&mut nsobj.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"a".p()))))
                .to_local_checked()
                .is_undefined(),
            c"nsobj->Get(context(), NewString(\"a\")).ToLocalChecked()->IsUndefined()"
        );
        check!(
            Ptr::to(&mut nsobj.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"b".p()))))
                .to_local_checked()
                .is_undefined(),
            c"nsobj->Get(context(), NewString(\"b\")).ToLocalChecked()->IsUndefined()"
        );
        // geta
        let geta =
            Ptr::to(&mut nsobj.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"geta".p()))))
                .to_local_checked();
        let a = Ptr::to(&mut geta.as_function().call(self.context(), geta, 0, Ptr::null())).to_local_checked();
        check!(a.is_undefined(), c"a->IsUndefined()");
        // getb
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            let getb = Ptr::to(
                &mut nsobj.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"getb".p()))),
            )
            .to_local_checked();
            check!(
                getb.as_function().call(self.context(), getb, 0, Ptr::null()).is_empty(),
                c"getb.As<v8::Function>()->Call(context(), getb, 0, nullptr).IsEmpty()"
            );
            check!(inner_try_catch.has_caught(), c"inner_try_catch.HasCaught()");
            check!(
                Ptr::to(&mut inner_try_catch.exception().instance_of(self.context(), reference_error)).from_just_move(),
                c"inner_try_catch.Exception() ->InstanceOf(context(), ReferenceError) .FromJust()"
            );
        }
        // radio
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(
                nsobj
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"radio".p())))
                    .is_empty(),
                c"nsobj->Get(context(), NewString(\"radio\")).IsEmpty()"
            );
            check!(inner_try_catch.has_caught(), c"inner_try_catch.HasCaught()");
            check!(
                Ptr::to(&mut inner_try_catch.exception().instance_of(self.context(), reference_error)).from_just_move(),
                c"inner_try_catch.Exception() ->InstanceOf(context(), ReferenceError) .FromJust()"
            );
        }
        // gaga
        let gaga =
            Ptr::to(&mut nsobj.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"gaga".p()))))
                .to_local_checked();
        check!(gaga.is_undefined(), c"gaga->IsUndefined()");
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        Ptr::to(&mut module.evaluate(self.context())).to_local_checked();
        check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
        // geta
        let geta =
            Ptr::to(&mut nsobj.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"geta".p()))))
                .to_local_checked();
        let a = Ptr::to(&mut geta.as_function().call(self.context(), geta, 0, Ptr::null())).to_local_checked();
        check_eq!(
            1,
            Ptr::to(&mut a.int32_value(self.context())).from_just_move(),
            c"1 == a->Int32Value(context()).FromJust()"
        );
        // getb
        let getb =
            Ptr::to(&mut nsobj.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"getb".p()))))
                .to_local_checked();
        let b = Ptr::to(&mut getb.as_function().call(self.context(), getb, 0, Ptr::null())).to_local_checked();
        check_eq!(
            2,
            Ptr::to(&mut b.int32_value(self.context())).from_just_move(),
            c"2 == b->Int32Value(context()).FromJust()"
        );
        // radio
        let radio =
            Ptr::to(&mut nsobj.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"radio".p()))))
                .to_local_checked();
        check_eq!(
            3,
            Ptr::to(&mut radio.int32_value(self.context())).from_just_move(),
            c"3 == radio->Int32Value(context()).FromJust()"
        );
        // gaga
        let gaga =
            Ptr::to(&mut nsobj.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"gaga".p()))))
                .to_local_checked();
        check_eq!(
            4,
            Ptr::to(&mut gaga.int32_value(self.context())).from_just_move(),
            c"4 == gaga->Int32Value(context()).FromJust()"
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_NAMESPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_namespace_test_test_info() {
    *MODULE_TEST_MODULE_NAMESPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ModuleNamespace".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/modules-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    690,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".p(),
                690,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".p(),
                690,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleNamespaceTest>(
                    TestFactoryImpl::<ModuleTestModuleNamespaceTest>::new_module_test_module_namespace_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ModuleTestModuleNamespaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MODULE_TEST_MODULE_NAMESPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: ModuleTestModuleNamespaceTestVtable {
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
pub struct ModuleTestModuleEvaluationTopLevelAwaitTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestModuleEvaluationTopLevelAwaitTest, base: TestWithContext);

impl ModuleTestModuleEvaluationTopLevelAwaitTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let mut sources: [Ptr<i8>; 3] =
            [c"await 42".p(), c"import 'await 42';".p(), c"import '42'; import 'await 42';".p()];
        for src in rt::values_in(sources.p()) {
            let source_text = TestWithIsolate::new_string(self, src);
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Ptr::to(&mut module.instantiate_module_2(
                    self.context(),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                ))
                .from_just_move(),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
            let promise = Local::cast_2(Ptr::to(&mut module.evaluate(self.context())).to_local_checked());
            check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
            check_eq_2!(promise.state(), c"promise->State() == v8::Promise::kFulfilled");
            check!(promise.result().is_undefined(), c"promise->Result()->IsUndefined()");
            check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        }
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_top_level_await_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleEvaluationTopLevelAwait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 795)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 795), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 795), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleEvaluationTopLevelAwaitTest>(TestFactoryImpl::<ModuleTestModuleEvaluationTopLevelAwaitTest>::new_module_test_module_evaluation_top_level_await_test())).0).release().cast())
    };
}

impl ModuleTestModuleEvaluationTopLevelAwaitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleEvaluationTopLevelAwaitTestVtable {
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
pub struct ModuleTestModuleEvaluationTopLevelAwaitErrorTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestModuleEvaluationTopLevelAwaitErrorTest, base: TestWithContext);

impl ModuleTestModuleEvaluationTopLevelAwaitErrorTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let mut sources: [Ptr<i8>; 3] = [
            c"await 42; throw 'boom';".p(),
            c"import 'await 42; throw \"boom\";';".p(),
            c"import '42'; import 'await 42; throw \"boom\";';".p(),
        ];
        for src in rt::values_in(sources.p()) {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            let source_text = TestWithIsolate::new_string(self, src);
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Ptr::to(&mut module.instantiate_module_2(
                    self.context(),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                ))
                .from_just_move(),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
            let promise = Local::cast_2(Ptr::to(&mut module.evaluate(self.context())).to_local_checked());
            let _cmp = matches!(module.get_status(), ModuleStatus::Errored);
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
            let _cmp = matches!(promise.state(), PromiseState::Rejected);
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            check!(
                promise.result().strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"promise->Result()->StrictEquals(NewString(\"boom\"))"
            );
            check!(
                module.get_exception().strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
            // TODO(cbruni) I am not sure, but this might not be supposed to throw
            // because it is async.
            check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        }
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_top_level_await_error_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleEvaluationTopLevelAwaitError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 825)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 825), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 825), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleEvaluationTopLevelAwaitErrorTest>(TestFactoryImpl::<ModuleTestModuleEvaluationTopLevelAwaitErrorTest>::new_module_test_module_evaluation_top_level_await_error_test())).0).release().cast())
    };
}

impl ModuleTestModuleEvaluationTopLevelAwaitErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleEvaluationTopLevelAwaitErrorTestVtable {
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
pub struct DynamicImportData {
    pub isolate: Ptr<Isolate>,
    pub resolver: Global<PromiseResolver>,
    pub context: Global<Context>,
    pub should_resolve: bool,
}

impl DynamicImportData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.context.destroy();
        self.resolver.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate_: Ptr<Isolate>,
        resolver_: Local<PromiseResolver>,
        context_: Local<Context>,
        should_resolve_: bool,
    ) {
        self.m().isolate = isolate_;
        self.m().resolver = Global::<PromiseResolver>::new();
        self.m().context = Global::<Context>::new();
        self.m().should_resolve = should_resolve_;
        self.resolver.reset_with_isolate(self.isolate, resolver_.p());
        self.context.reset_with_isolate(self.isolate, context_.p());
    }
}

pub unsafe fn do_host_import_module_dynamically(data: Local<Data>) {
    rt::scoped!(unique_ptr<DynamicImportData, default_delete<DynamicImportData>>, import_data_ = unique_ptr::<DynamicImportData, default_delete<DynamicImportData>>::with_ptr(data.as_external().value(EXTERNAL_POINTER_TYPE_TAG_DEFAULT).cast()));
    let isolate = import_data_.isolate;
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let resolver = import_data_.resolver.get(isolate);
    let realm = import_data_.context.get(isolate);
    rt::object!(context_scope = ContextScope::construct(realm));
    if import_data_.should_resolve {
        resolver.resolve(realm, Local::from_local_boolean(true_(isolate))).to_checked();
    } else {
        resolver
            .reject(
                realm,
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(isolate, c"boom".p(), NewStringType::Normal, -1))
                        .to_local_checked(),
                ),
            )
            .to_checked();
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
    let resolver = Ptr::to(&mut PromiseResolver::make(context)).to_local_checked();
    let data = rt::operator_new(size_of::<DynamicImportData>()).cast::<DynamicImportData>();
    data.construct(isolate, resolver, context, true);
    context.get_microtask_queue().cast::<MicrotaskQueue>().enqueue_microtask_isolate_fn_data(
        isolate,
        Some(do_host_import_module_dynamically_plain),
        Local::from_local_external(External::make(isolate, data.cast(), EXTERNAL_POINTER_TYPE_TAG_DEFAULT)),
    );
    MaybeLocal::from_local(resolver.get_promise())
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
    let resolver = Ptr::to(&mut PromiseResolver::make(context)).to_local_checked();
    let data = rt::operator_new(size_of::<DynamicImportData>()).cast::<DynamicImportData>();
    data.construct(isolate, resolver, context, false);
    context.get_microtask_queue().cast::<MicrotaskQueue>().enqueue_microtask_isolate_fn_data(
        isolate,
        Some(do_host_import_module_dynamically_plain),
        Local::from_local_external(External::make(isolate, data.cast(), EXTERNAL_POINTER_TYPE_TAG_DEFAULT)),
    );
    MaybeLocal::from_local(resolver.get_promise())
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

rt::derives!(ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest, base: TestWithContext);

impl ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::isolate(self).set_microtasks_policy(MicrotasksPolicy::Explicit);
        TestWithIsolate::isolate(self)
            .set_host_import_module_dynamically_callback(Some(host_import_module_dynamically_callback_resolve_plain));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let mut sources: [Ptr<i8>; 3] = [
            c"await import('foo');".p(),
            c"import 'await import(\"foo\");';".p(),
            c"import '42'; import 'await import(\"foo\");';".p(),
        ];
        for src in rt::values_in(sources.p()) {
            let source_text = TestWithIsolate::new_string(self, src);
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Ptr::to(&mut module.instantiate_module_2(
                    self.context(),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                ))
                .from_just_move(),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
            let promise = Local::cast_2(Ptr::to(&mut module.evaluate(self.context())).to_local_checked());
            check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
            let _cmp = matches!(promise.state(), PromiseState::Pending);
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kPending");
            check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
            TestWithIsolate::isolate(self).perform_microtask_checkpoint();
            check_eq_2!(promise.state(), c"promise->State() == v8::Promise::kFulfilled");
        }
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_top_level_await_dynamic_import_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleEvaluationTopLevelAwaitDynamicImport".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 926)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 926), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 926), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest>(TestFactoryImpl::<ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest>::new_module_test_module_evaluation_top_level_await_dynamic_import_test())).0).release().cast())
    };
}

impl ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleEvaluationTopLevelAwaitDynamicImportTestVtable {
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
pub struct ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest, base: TestWithContext);

impl ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::isolate(self).set_microtasks_policy(MicrotasksPolicy::Explicit);
        TestWithIsolate::isolate(self)
            .set_host_import_module_dynamically_callback(Some(host_import_module_dynamically_callback_reject_plain));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let mut sources: [Ptr<i8>; 3] = [
            c"await import('foo');".p(),
            c"import 'await import(\"foo\");';".p(),
            c"import '42'; import 'await import(\"foo\");';".p(),
        ];
        for src in rt::values_in(sources.p()) {
            let source_text = TestWithIsolate::new_string(self, src);
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            check!(
                Ptr::to(&mut module.instantiate_module_2(
                    self.context(),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                ))
                .from_just_move(),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
            let promise = Local::cast_2(Ptr::to(&mut module.evaluate(self.context())).to_local_checked());
            check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
            let _cmp = matches!(promise.state(), PromiseState::Pending);
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kPending");
            check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
            TestWithIsolate::isolate(self).perform_microtask_checkpoint();
            let _cmp = matches!(module.get_status(), ModuleStatus::Errored);
            rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
            let _cmp = matches!(promise.state(), PromiseState::Rejected);
            rt::check!(_cmp, v8_fatal, c"promise->State() == v8::Promise::kRejected");
            check!(
                promise.result().strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"promise->Result()->StrictEquals(NewString(\"boom\"))"
            );
            check!(
                module.get_exception().strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"boom".p()))),
                c"module->GetException()->StrictEquals(NewString(\"boom\"))"
            );
            check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        }
    }
}

pub static MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_evaluation_top_level_await_dynamic_import_error_test_test_info() {
    *MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleEvaluationTopLevelAwaitDynamicImportError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 962)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 962), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 962), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest>(TestFactoryImpl::<ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest>::new_module_test_module_evaluation_top_level_await_dynamic_import_error_test())).0).release().cast())
    };
}

impl ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_EVALUATION_TOP_LEVEL_AWAIT_DYNAMIC_IMPORT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleEvaluationTopLevelAwaitDynamicImportErrorTestVtable {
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
pub struct ModuleTestTerminateExecutionTopLevelAwaitSyncTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestTerminateExecutionTopLevelAwaitSyncTest, base: TestWithContext);

impl ModuleTestTerminateExecutionTopLevelAwaitSyncTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        self.context()
            .global()
            .set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"terminate".p())),
                Local::from_local_function(
                    Ptr::to(&mut Function::make(
                        self.context(),
                        Some(|info: *const FunctionCallbackInfo<Value>| {
                            let info = Ptr::new(info);
                            info.get_isolate().terminate_execution();
                        }),
                        Local::new(),
                        0,
                        ConstructorBehavior::Allow,
                        SideEffectType::HasSideEffect,
                    ))
                    .to_local_checked(),
                ),
            )
            .to_checked();
        let source_text = TestWithIsolate::new_string(self, c"terminate(); while (true) {}".p());
        let origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(
            Ptr::to(&mut module.instantiate_module_2(
                self.context(),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        check!(module.evaluate(self.context()).is_empty(), c"module->Evaluate(context()).IsEmpty()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
        let _cmp = matches!(module.get_status(), ModuleStatus::Errored);
        rt::check!(_cmp, v8_fatal, c"module->GetStatus() == Module::kErrored");
        let _cmp =
            cmp_eq_impl_local(Ptr::to(&mut module.get_exception()), Ptr::to(&mut null(TestWithIsolate::isolate(self))));
        rt::check!(_cmp, v8_fatal, c"module->GetException() == v8::Null(isolate())");
    }
}

pub static MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_SYNC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_terminate_execution_top_level_await_sync_test_test_info() {
    *MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_SYNC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateExecutionTopLevelAwaitSync".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1002)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1002), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1002), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestTerminateExecutionTopLevelAwaitSyncTest>(TestFactoryImpl::<ModuleTestTerminateExecutionTopLevelAwaitSyncTest>::new_module_test_terminate_execution_top_level_await_sync_test())).0).release().cast())
    };
}

impl ModuleTestTerminateExecutionTopLevelAwaitSyncTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_SYNC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestTerminateExecutionTopLevelAwaitSyncTestVtable {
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
pub struct ModuleTestTerminateExecutionTopLevelAwaitAsyncTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestTerminateExecutionTopLevelAwaitAsyncTest, base: TestWithContext);

impl ModuleTestTerminateExecutionTopLevelAwaitAsyncTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        self.context()
            .global()
            .set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"terminate".p())),
                Local::from_local_function(
                    Ptr::to(&mut Function::make(
                        self.context(),
                        Some(|info: *const FunctionCallbackInfo<Value>| {
                            let info = Ptr::new(info);
                            info.get_isolate().terminate_execution();
                        }),
                        Local::new(),
                        0,
                        ConstructorBehavior::Allow,
                        SideEffectType::HasSideEffect,
                    ))
                    .to_local_checked(),
                ),
            )
            .to_checked();
        let eval_promise = Ptr::to(&mut PromiseResolver::make(self.context())).to_local_checked();
        self.context()
            .global()
            .set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"evalPromise".p())),
                Local::from_local_promise_resolver(eval_promise),
            )
            .to_checked();
        let source_text = TestWithIsolate::new_string(self, c"await evalPromise; terminate(); while (true) {}".p());
        let origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(
            Ptr::to(&mut module.instantiate_module_2(
                self.context(),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        let promise = Local::cast_2(Ptr::to(&mut module.evaluate(self.context())).to_local_checked());
        let _cmp = matches!(module.get_status(), ModuleStatus::Evaluated);
        rt::check!(_cmp, v8_fatal, c"module->GetStatus() == Module::kEvaluated");
        let _cmp = matches!(promise.state(), PromiseState::Pending);
        rt::check!(_cmp, v8_fatal, c"promise->State() == Promise::PromiseState::kPending");
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(!try_catch.has_terminated(), c"!try_catch.HasTerminated()");
        eval_promise
            .resolve(self.context(), Local::from_local_primitive(undefined(TestWithIsolate::isolate(self))))
            .to_checked();
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
        let _cmp = matches!(promise.state(), PromiseState::Pending);
        rt::check!(_cmp, v8_fatal, c"promise->State() == Promise::PromiseState::kPending");
        // The termination exception doesn't trigger the module's
        // catch handler, so the module isn't transitioned to Errored.
        let _cmp = matches!(module.get_status(), ModuleStatus::Evaluated);
        rt::check!(_cmp, v8_fatal, c"module->GetStatus() == Module::kEvaluated");
    }
}

pub static MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_ASYNC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_terminate_execution_top_level_await_async_test_test_info() {
    *MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_ASYNC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateExecutionTopLevelAwaitAsync".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1033)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1033), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1033), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestTerminateExecutionTopLevelAwaitAsyncTest>(TestFactoryImpl::<ModuleTestTerminateExecutionTopLevelAwaitAsyncTest>::new_module_test_terminate_execution_top_level_await_async_test())).0).release().cast())
    };
}

impl ModuleTestTerminateExecutionTopLevelAwaitAsyncTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_TERMINATE_EXECUTION_TOP_LEVEL_AWAIT_ASYNC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestTerminateExecutionTopLevelAwaitAsyncTestVtable {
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
    check_eq!(0, import_attributes.length(), c"0 == import_attributes->Length()");
    let isolate = Isolate::get_current();
    if specifier.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"./async_leaf.js".p(), NewStringType::Normal, -1))
            .to_local_checked(),
    )) {
        MaybeLocal::from_local(ASYNC_LEAF_MODULE_GLOBAL.p().get(isolate))
    } else if specifier.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"./sync_leaf.js".p(), NewStringType::Normal, -1))
            .to_local_checked(),
    )) {
        MaybeLocal::from_local(SYNC_LEAF_MODULE_GLOBAL.p().get(isolate))
    } else if specifier.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"./cycle_self.js".p(), NewStringType::Normal, -1))
            .to_local_checked(),
    )) {
        MaybeLocal::from_local(CYCLE_SELF_MODULE_GLOBAL.p().get(isolate))
    } else if specifier.strict_equals(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, c"./cycle_one.js".p(), NewStringType::Normal, -1))
            .to_local_checked(),
    )) {
        MaybeLocal::from_local(CYCLE_ONE_MODULE_GLOBAL.p().get(isolate))
    } else {
        check!(
            specifier.strict_equals(Local::from_local(
                Ptr::to(&mut String::new_from_utf8(isolate, c"./cycle_two.js".p(), NewStringType::Normal, -1))
                    .to_local_checked()
            )),
            c"specifier->StrictEquals( String::NewFromUtf8(isolate, \"./cycle_two.js\").ToLocalChecked())"
        );
        MaybeLocal::from_local(CYCLE_TWO_MODULE_GLOBAL.p().get(isolate))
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

rt::derives!(ModuleTestIsGraphAsyncTopLevelAwaitTest, base: TestWithContext);

impl ModuleTestIsGraphAsyncTopLevelAwaitTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        {
            let source_text = TestWithIsolate::new_string(self, c"await notExecuted();".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"async_leaf.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let async_leaf_module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            ASYNC_LEAF_MODULE_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), async_leaf_module.p());
            check!(Ptr::to(&mut async_leaf_module.instantiate_module_2(self.context(), Some(resolve_callback_for_is_graph_async_top_level_await_plain), None)).from_just_move(), c"async_leaf_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            check!(async_leaf_module.is_graph_async(), c"async_leaf_module->IsGraphAsync()");
        }
        {
            let source_text = TestWithIsolate::new_string(self, c"notExecuted();".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"sync_leaf.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let sync_leaf_module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            SYNC_LEAF_MODULE_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), sync_leaf_module.p());
            check!(Ptr::to(&mut sync_leaf_module.instantiate_module_2(self.context(), Some(resolve_callback_for_is_graph_async_top_level_await_plain), None)).from_just_move(), c"sync_leaf_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            check!(!sync_leaf_module.is_graph_async(), c"!sync_leaf_module->IsGraphAsync()");
        }
        {
            let source_text = TestWithIsolate::new_string(self, c"import './async_leaf.js'".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"import_async.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check!(
                Ptr::to(&mut module.instantiate_module_2(
                    self.context(),
                    Some(resolve_callback_for_is_graph_async_top_level_await_plain),
                    None
                ))
                .from_just_move(),
                c"module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()"
            );
            check!(module.is_graph_async(), c"module->IsGraphAsync()");
        }
        {
            let source_text = TestWithIsolate::new_string(self, c"import './sync_leaf.js'".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"import_sync.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check!(
                Ptr::to(&mut module.instantiate_module_2(
                    self.context(),
                    Some(resolve_callback_for_is_graph_async_top_level_await_plain),
                    None
                ))
                .from_just_move(),
                c"module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()"
            );
            check!(!module.is_graph_async(), c"!module->IsGraphAsync()");
        }
        {
            let source_text =
                TestWithIsolate::new_string(self, c"import './cycle_self.js'\nimport './async_leaf.js'".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"cycle_self.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let cycle_self_module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            CYCLE_SELF_MODULE_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), cycle_self_module.p());
            check!(Ptr::to(&mut cycle_self_module.instantiate_module_2(self.context(), Some(resolve_callback_for_is_graph_async_top_level_await_plain), None)).from_just_move(), c"cycle_self_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            check!(cycle_self_module.is_graph_async(), c"cycle_self_module->IsGraphAsync()");
        }
        {
            let source_text1 = TestWithIsolate::new_string(self, c"import './cycle_two.js'".p());
            let origin1 = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"cycle_one.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source1 = ScriptCompilerSource::with_origin(source_text1, origin1.p(), Ptr::null(), Ptr::null())
            );
            let cycle_one_module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source1.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            CYCLE_ONE_MODULE_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), cycle_one_module.p());
            let source_text2 =
                TestWithIsolate::new_string(self, c"import './cycle_one.js'\nimport './async_leaf.js'".p());
            let origin2 = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"cycle_two.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source2 = ScriptCompilerSource::with_origin(source_text2, origin2.p(), Ptr::null(), Ptr::null())
            );
            let cycle_two_module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source2.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            CYCLE_TWO_MODULE_GLOBAL.p().reset_with_isolate(TestWithIsolate::isolate(self), cycle_two_module.p());
            check!(Ptr::to(&mut cycle_one_module.instantiate_module_2(self.context(), Some(resolve_callback_for_is_graph_async_top_level_await_plain), None)).from_just_move(), c"cycle_one_module ->InstantiateModule(context(), ResolveCallbackForIsGraphAsyncTopLevelAwait) .FromJust()");
            check!(cycle_one_module.is_graph_async(), c"cycle_one_module->IsGraphAsync()");
            check!(cycle_two_module.is_graph_async(), c"cycle_two_module->IsGraphAsync()");
        }
        ASYNC_LEAF_MODULE_GLOBAL.p().reset();
        SYNC_LEAF_MODULE_GLOBAL.p().reset();
        CYCLE_SELF_MODULE_GLOBAL.p().reset();
        CYCLE_ONE_MODULE_GLOBAL.p().reset();
        CYCLE_TWO_MODULE_GLOBAL.p().reset();
    }
}

pub static MODULE_TEST_IS_GRAPH_ASYNC_TOP_LEVEL_AWAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_is_graph_async_top_level_await_test_test_info() {
    *MODULE_TEST_IS_GRAPH_ASYNC_TOP_LEVEL_AWAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsGraphAsyncTopLevelAwait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1115)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1115), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestIsGraphAsyncTopLevelAwaitTest>(TestFactoryImpl::<ModuleTestIsGraphAsyncTopLevelAwaitTest>::new_module_test_is_graph_async_top_level_await_test())).0).release().cast())
    };
}

impl ModuleTestIsGraphAsyncTopLevelAwaitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_IS_GRAPH_ASYNC_TOP_LEVEL_AWAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestIsGraphAsyncTopLevelAwaitTestVtable {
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

pub static RESOLVE_SOURCE_RETURN_OBJECT_INVOKED: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn resolve_source_return_object(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    let isolate = Isolate::get_current();
    check!(!specifier.base.is_empty(), c"!specifier.IsEmpty()");
    rt::object!(specifier_utf8 = Utf8Value::construct(isolate, Local::from_local(specifier)));
    check_eq!(
        0,
        strcmp(c"my-mod".as_ptr(), (*specifier_utf8).deref_mut().raw()),
        c"0 == strcmp(\"my-mod\", *specifier_utf8)"
    );
    check_eq!(0, import_attributes.length(), c"0 == import_attributes->Length()");
    *RESOLVE_SOURCE_RETURN_OBJECT_INVOKED.p().m() = true;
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

rt::derives!(ModuleTestIsGraphAsyncImportSourceTest, base: TestWithContext);

impl ModuleTestIsGraphAsyncImportSourceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(f = FlagScope::<bool>::construct(V8_FLAGS.p().js_source_phase_imports.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // Check that v8::Module::is_graph_async() returns false for source
        // phase imports.

        let url = TestWithIsolate::new_string(self, c"www.google.com".p());
        let source_text = TestWithIsolate::new_string(self, c"import source modSource from 'my-mod';".p());
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(url),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                true,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin, Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!*RESOLVE_SOURCE_RETURN_OBJECT_INVOKED.p(), c"!resolve_source_return_object_invoked");
        check!(module.instantiate_module_2(self.context(), Some(|context: usize, specifier: usize, import_attributes: usize, referrer: usize| -> MaybeLocal<Module> {
            rt::same_bytes::<_, Local<Context>>(context);
            rt::same_bytes::<_, Local<String>>(specifier);
            rt::same_bytes::<_, Local<FixedArray>>(import_attributes);
            rt::same_bytes::<_, Local<Module>>(referrer);
            // There is no evaluation phase import.
            unreachable!()
        }), Some(resolve_source_return_object_plain)).is_just(), c"module ->InstantiateModule( context(), [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Module> { UNREACHABLE(); }, ResolveSourceReturnObject) .IsJust()");
        check!(*RESOLVE_SOURCE_RETURN_OBJECT_INVOKED.p(), c"resolve_source_return_object_invoked");
        // is_graph_async should return false
        check_eq!(module.is_graph_async(), false, c"module->IsGraphAsync() == false");
    }
}

pub static MODULE_TEST_IS_GRAPH_ASYNC_IMPORT_SOURCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_is_graph_async_import_source_test_test_info() {
    *MODULE_TEST_IS_GRAPH_ASYNC_IMPORT_SOURCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsGraphAsyncImportSource".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1239)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1239), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1239), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestIsGraphAsyncImportSourceTest>(TestFactoryImpl::<ModuleTestIsGraphAsyncImportSourceTest>::new_module_test_is_graph_async_import_source_test())).0).release().cast())
    };
}

impl ModuleTestIsGraphAsyncImportSourceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_IS_GRAPH_ASYNC_IMPORT_SOURCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestIsGraphAsyncImportSourceTestVtable {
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

/// Regression test: reset_graph must handle source phase imports that store a
/// JSReceiver (not a Module) in requested_modules. Previously a DCHECK assumed
/// entries were either Undefined or WasmModuleObject, which is too narrow.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestResetGraphWithSourcePhaseImportTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestResetGraphWithSourcePhaseImportTest, base: TestWithContext);

impl ModuleTestResetGraphWithSourcePhaseImportTest {
    pub unsafe fn test_body(&self) {
        rt::object!(f = FlagScope::<bool>::construct(V8_FLAGS.p().js_source_phase_imports.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // A module with both a source phase import and an evaluation phase import.
        // The evaluation phase import will fail to resolve, triggering reset_graph
        // which must safely skip the source phase entry.
        let url = TestWithIsolate::new_string(self, c"www.google.com".p());
        let source_text = TestWithIsolate::new_string(
            self,
            c"import source modSource from 'source-mod';import val from 'eval-mod';".p(),
        );
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(url),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                true,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin, Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        // instantiate_module should fail because the evaluation callback fails.
        // The source callback succeeds and returns a plain Object (not a Module).
        // reset_graph then walks requested_modules which contains that plain Object.
        check!(module.instantiate_module_2(self.context(), Some(|context: usize, specifier: usize, import_attributes: usize, referrer: usize| -> MaybeLocal<Module> {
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
            MaybeLocal::from_local(Object::make(Isolate::get_current()))
        })).is_nothing(), c"module ->InstantiateModule( context(), [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Module> { return {}; }, [](Local<Context> context, Local<String> specifier, Local<FixedArray> import_attributes, Local<Module> referrer) -> MaybeLocal<Object> { return Object::New(Isolate::GetCurrent()); }) .IsNothing()");
        // Module should be back to unlinked after the failed instantiation.
        let _cmp = matches!(module.get_status(), ModuleStatus::Uninstantiated);
        rt::check!(_cmp, v8_fatal, c"module->GetStatus() == Module::kUninstantiated");
    }
}

pub static MODULE_TEST_RESET_GRAPH_WITH_SOURCE_PHASE_IMPORT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_reset_graph_with_source_phase_import_test_test_info() {
    *MODULE_TEST_RESET_GRAPH_WITH_SOURCE_PHASE_IMPORT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResetGraphWithSourcePhaseImport".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1279)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1279), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1279), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestResetGraphWithSourcePhaseImportTest>(TestFactoryImpl::<ModuleTestResetGraphWithSourcePhaseImportTest>::new_module_test_reset_graph_with_source_phase_import_test())).0).release().cast())
    };
}

impl ModuleTestResetGraphWithSourcePhaseImportTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_RESET_GRAPH_WITH_SOURCE_PHASE_IMPORT_TEST_VTABLE));
        // Regression test: reset_graph must handle source phase imports that store a
        // JSReceiver (not a Module) in requested_modules. Previously a DCHECK assumed
        // entries were either Undefined or WasmModuleObject, which is too narrow.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestResetGraphWithSourcePhaseImportTestVtable {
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
pub struct ModuleTestHasTopLevelAwaitTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestHasTopLevelAwaitTest, base: TestWithContext);

impl ModuleTestHasTopLevelAwaitTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        {
            let source_text = TestWithIsolate::new_string(self, c"await notExecuted();".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"async_leaf.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let async_leaf_module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check!(async_leaf_module.has_top_level_await(), c"async_leaf_module->HasTopLevelAwait()");
        }
        let source_text = TestWithIsolate::new_string(self, c"notExecuted();".p());
        let origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"sync_leaf.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let sync_leaf_module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!sync_leaf_module.has_top_level_await(), c"!sync_leaf_module->HasTopLevelAwait()");
    }
}

pub static MODULE_TEST_HAS_TOP_LEVEL_AWAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_has_top_level_await_test_test_info() {
    *MODULE_TEST_HAS_TOP_LEVEL_AWAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HasTopLevelAwait".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/modules-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1323,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".p(),
                1323,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/modules-unittest.cc".p(),
                1323,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrModuleTestHasTopLevelAwaitTest>(
                    TestFactoryImpl::<ModuleTestHasTopLevelAwaitTest>::new_module_test_has_top_level_await_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ModuleTestHasTopLevelAwaitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MODULE_TEST_HAS_TOP_LEVEL_AWAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: ModuleTestHasTopLevelAwaitTestVtable {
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
pub struct ModuleTestAsyncEvaluatingInEvaluateEntryPointTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestAsyncEvaluatingInEvaluateEntryPointTest, base: TestWithContext);

impl ModuleTestAsyncEvaluatingInEvaluateEntryPointTest {
    pub unsafe fn test_body(&self) {
        // This test relies on v8::Module::evaluate _not_ performing a microtask
        // checkpoint.
        TestWithIsolate::isolate(self).set_microtasks_policy(MicrotasksPolicy::Explicit);
        let source_text = TestWithIsolate::new_string(self, c"await 0;".p());
        let origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"async_leaf.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let async_leaf_module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check_eq!(async_leaf_module.get_status(), c"Module::kUninstantiated == async_leaf_module->GetStatus()");
        check!(
            Ptr::to(&mut async_leaf_module.instantiate_module_2(
                self.context(),
                Some(compile_specifier_as_module_resolve_callback_plain),
                None
            ))
            .from_just_move(),
            c"async_leaf_module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
        );
        check_eq_3!(async_leaf_module.get_status(), c"Module::kInstantiated == async_leaf_module->GetStatus()");
        let promise1 = Local::cast_2(Ptr::to(&mut async_leaf_module.evaluate(self.context())).to_local_checked());
        check_eq_5!(async_leaf_module.get_status(), c"Module::kEvaluated == async_leaf_module->GetStatus()");
        let promise2 = Local::cast_2(Ptr::to(&mut async_leaf_module.evaluate(self.context())).to_local_checked());
        let _cmp = cmp_eq_impl_local(promise1.p(), promise2.p());
        rt::check!(_cmp, v8_fatal, c"promise1 == promise2");
        TestWithIsolate::isolate(self).perform_microtask_checkpoint();
        let _cmp = matches!(promise1.state(), PromiseState::Fulfilled);
        rt::check!(_cmp, v8_fatal, c"v8::Promise::kFulfilled == promise1->State()");
    }
}

pub static MODULE_TEST_ASYNC_EVALUATING_IN_EVALUATE_ENTRY_POINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_async_evaluating_in_evaluate_entry_point_test_test_info() {
    *MODULE_TEST_ASYNC_EVALUATING_IN_EVALUATE_ENTRY_POINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsyncEvaluatingInEvaluateEntryPoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1344)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1344), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1344), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestAsyncEvaluatingInEvaluateEntryPointTest>(TestFactoryImpl::<ModuleTestAsyncEvaluatingInEvaluateEntryPointTest>::new_module_test_async_evaluating_in_evaluate_entry_point_test())).0).release().cast())
    };
}

impl ModuleTestAsyncEvaluatingInEvaluateEntryPointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_ASYNC_EVALUATING_IN_EVALUATE_ENTRY_POINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestAsyncEvaluatingInEvaluateEntryPointTestVtable {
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
        INDEX_MODULES_GLOBAL.p().size(),
        c"module_request_index <= index_modules_global.size()"
    );
    MaybeLocal::from_local(INDEX_MODULES_GLOBAL.p().index_mut(module_request_index).get(isolate))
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

rt::derives!(ModuleTestModuleInstantiationByIndexTest, base: TestWithContext);

impl ModuleTestModuleInstantiationByIndexTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let module: Local<Module>;
        {
            let source_text = TestWithIsolate::new_string(
                self,
                c"import { x } from './dep1.js';\nexport { y } from './dep2.js';\nexport const z = x;\n".p(),
            );
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"main.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = module.get_module_requests();
            check_eq!(2, module_requests.length(), c"2 == module_requests->Length()");
            // Verify the requests are in expected order
            let module_request_0 = module_requests.get(0).as_module_request();
            check!(
                TestWithIsolate::new_string(self, c"./dep1.js".p())
                    .strict_equals(Local::from_local(module_request_0.get_specifier())),
                c"NewString(\"./dep1.js\")->StrictEquals(module_request_0->GetSpecifier())"
            );
            let module_request_1 = module_requests.get(1).as_module_request();
            check!(
                TestWithIsolate::new_string(self, c"./dep2.js".p())
                    .strict_equals(Local::from_local(module_request_1.get_specifier())),
                c"NewString(\"./dep2.js\")->StrictEquals(module_request_1->GetSpecifier())"
            );
        }
        // Create dependency modules to be resolved by index
        {
            let source_text = TestWithIsolate::new_string(self, c"export const x = 42;".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"dep1.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let mut dep1 = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            INDEX_MODULES_GLOBAL.p().emplace_back_with_2_args_2(Ptr::to(&mut TestWithIsolate::isolate(self)), dep1.p());
        }
        {
            let source_text = TestWithIsolate::new_string(self, c"export const y = 24;".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"dep2.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            let mut dep2 = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            INDEX_MODULES_GLOBAL.p().emplace_back_with_2_args_2(Ptr::to(&mut TestWithIsolate::isolate(self)), dep2.p());
        }
        // Instantiate using index-based callback
        check!(Ptr::to(&mut module.instantiate_module(self.context(), Some(resolve_module_by_index_callback_plain), Some(resolve_source_by_index_unreachable_callback_plain))).from_just_move(), c"module ->InstantiateModule(context(), ResolveModuleByIndexCallback, ResolveSourceByIndexUnreachableCallback) .FromJust()");
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        // Verify evaluation works
        let result = MaybeLocal::from_maybe_local(module.evaluate(self.context()));
        check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
        let promise = Local::<Promise>::cast(result.to_local_checked());
        check_eq_2!(promise.state(), c"promise->State() == v8::Promise::kFulfilled");
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check_eq!(42, Ptr::to(&mut module.get_module_namespace(ModuleImportPhase::Evaluation).as_().get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"z".p())))).to_local_checked().int32_value(self.context()).to_checked(), c"42 == module->GetModuleNamespace() .As<v8::Object>() ->Get(context(), NewString(\"z\")) .ToLocalChecked() ->Int32Value(context()) .ToChecked()");
        check_eq!(24, Ptr::to(&mut module.get_module_namespace(ModuleImportPhase::Evaluation).as_().get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"y".p())))).to_local_checked().int32_value(self.context()).to_checked(), c"24 == module->GetModuleNamespace() .As<v8::Object>() ->Get(context(), NewString(\"y\")) .ToLocalChecked() ->Int32Value(context()) .ToChecked()");
        // Clean up
        for mod_ in rt::each(INDEX_MODULES_GLOBAL.p().begin_mut().__i, INDEX_MODULES_GLOBAL.p().end_mut().__i) {
            mod_.reset();
        }
        INDEX_MODULES_GLOBAL.p().clear_2();
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_by_index_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleInstantiationByIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1389)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1389), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1389), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleInstantiationByIndexTest>(TestFactoryImpl::<ModuleTestModuleInstantiationByIndexTest>::new_module_test_module_instantiation_by_index_test())).0).release().cast())
    };
}

impl ModuleTestModuleInstantiationByIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleInstantiationByIndexTestVtable {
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

pub static RESOLVE_MODULE_BY_INDEX_FAILURE_CALLED: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn resolve_module_by_index_failure_callback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    check!(!*RESOLVE_MODULE_BY_INDEX_FAILURE_CALLED.p(), c"!resolve_module_by_index_failure_called");
    *RESOLVE_MODULE_BY_INDEX_FAILURE_CALLED.p().m() = true;
    let isolate = Isolate::get_current();
    let mut message = rt::room!(string);
    {
        rt::temp!(t, string);
        to_string_usize(t.p().raw(), module_request_index);
        rt::object!(string, t_2 = add_str(c"module ".p(), t.live()));
        add_string(message.p(), t_2, c" not found".p());
    }
    let _message = rt::guard(message.p());
    isolate.throw_exception(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, message.c_str(), NewStringType::Normal, -1)).to_local_checked(),
    ));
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

rt::derives!(ModuleTestModuleInstantiationByIndexFailureTest, base: TestWithContext);

impl ModuleTestModuleInstantiationByIndexFailureTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let module: Local<Module>;
        {
            let source_text =
                TestWithIsolate::new_string(self, c"import './dep1.js';\nimport './dep2.js';\nimport './dep3.js';".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"main.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = module.get_module_requests();
            check_eq!(3, module_requests.length(), c"3 == module_requests->Length()");
        }
        // Instantiation should fail and the callback should only be called once.
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(module.instantiate_module(self.context(), Some(resolve_module_by_index_failure_callback_plain), Some(resolve_source_by_index_unreachable_callback_plain)).is_nothing(), c"module ->InstantiateModule(context(), ResolveModuleByIndexFailureCallback, ResolveSourceByIndexUnreachableCallback) .IsNothing()");
            check!(inner_try_catch.has_caught(), c"inner_try_catch.HasCaught()");
            check!(
                inner_try_catch
                    .exception()
                    .strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"module 0 not found".p()))),
                c"inner_try_catch.Exception()->StrictEquals( NewString(\"module 0 not found\"))"
            );
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        }
        // Should not leak to the outer try-catch.
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_FAILURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_by_index_failure_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_FAILURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleInstantiationByIndexFailure".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1486)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1486), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1486), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleInstantiationByIndexFailureTest>(TestFactoryImpl::<ModuleTestModuleInstantiationByIndexFailureTest>::new_module_test_module_instantiation_by_index_failure_test())).0).release().cast())
    };
}

impl ModuleTestModuleInstantiationByIndexFailureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_FAILURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleInstantiationByIndexFailureTestVtable {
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

pub static RESOLVE_SOURCE_BY_INDEX_FAILURE_CALLED: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn resolve_source_by_index_failure_callback(
    context: Local<Context>,
    module_request_index: usize,
    referrer: Local<Module>,
) -> MaybeLocal<Object> {
    check!(!*RESOLVE_SOURCE_BY_INDEX_FAILURE_CALLED.p(), c"!resolve_source_by_index_failure_called");
    *RESOLVE_SOURCE_BY_INDEX_FAILURE_CALLED.p().m() = true;
    let isolate = Isolate::get_current();
    let mut message = rt::room!(string);
    {
        rt::temp!(t, string);
        to_string_usize(t.p().raw(), module_request_index);
        rt::object!(string, t_2 = add_str(c"module source ".p(), t.live()));
        add_string(message.p(), t_2, c" not found".p());
    }
    let _message = rt::guard(message.p());
    isolate.throw_exception(Local::from_local(
        Ptr::to(&mut String::new_from_utf8(isolate, message.c_str(), NewStringType::Normal, -1)).to_local_checked(),
    ));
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

rt::derives!(ModuleTestModuleInstantiationByIndexWithSourceFaliureTest, base: TestWithContext);

impl ModuleTestModuleInstantiationByIndexWithSourceFaliureTest {
    pub unsafe fn test_body(&self) {
        let prev_import_attributes = V8_FLAGS.js_source_phase_imports.to_value();
        V8_FLAGS.js_source_phase_imports.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let module: Local<Module>;
        {
            let source_text =
                TestWithIsolate::new_string(self, c"import source mod from './foo.wasm;'\nexport { mod };\n".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"main.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = module.get_module_requests();
            check_eq!(1, module_requests.length(), c"1 == module_requests->Length()");
        }
        // Instantiation should fail and the callback should only be called once.
        {
            rt::object!(inner_try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(module.instantiate_module(self.context(), Some(resolve_module_by_index_unreachable_callback_plain), Some(resolve_source_by_index_failure_callback_plain)).is_nothing(), c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback, ResolveSourceByIndexFailureCallback) .IsNothing()");
            check!(inner_try_catch.has_caught(), c"inner_try_catch.HasCaught()");
            check!(
                inner_try_catch.exception().strict_equals(Local::from_local(TestWithIsolate::new_string(
                    self,
                    c"module source 0 not found".p()
                ))),
                c"inner_try_catch.Exception()->StrictEquals( NewString(\"module source 0 not found\"))"
            );
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        }
        // Should not leak to the outer try-catch.
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        V8_FLAGS.js_source_phase_imports.set(prev_import_attributes);
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_FALIURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_by_index_with_source_faliure_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_FALIURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleInstantiationByIndexWithSourceFaliure".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1543)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1543), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1543), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleInstantiationByIndexWithSourceFaliureTest>(TestFactoryImpl::<ModuleTestModuleInstantiationByIndexWithSourceFaliureTest>::new_module_test_module_instantiation_by_index_with_source_faliure_test())).0).release().cast())
    };
}

impl ModuleTestModuleInstantiationByIndexWithSourceFaliureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_FALIURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleInstantiationByIndexWithSourceFaliureTestVtable {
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
    *RESOLVE_SOURCE_BY_INDEX_CALLED.p().m() = true;
    let isolate = Isolate::get_current();
    MaybeLocal::from_local(WASM_MODULE_GLOBAL.p().get(isolate))
}

pub unsafe fn resolve_source_by_index_callback_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Object> {
    resolve_source_by_index_callback(rt::same_bytes(p0), p1, rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestModuleInstantiationByIndexWithSourceTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestModuleInstantiationByIndexWithSourceTest, base: TestWithContext);

impl ModuleTestModuleInstantiationByIndexWithSourceTest {
    pub unsafe fn test_body(&self) {
        let prev_import_attributes = V8_FLAGS.js_source_phase_imports.to_value();
        V8_FLAGS.js_source_phase_imports.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let module: Local<Module>;
        {
            let source_text =
                TestWithIsolate::new_string(self, c"import source mod from './foo.wasm';\nexport { mod };\n".p());
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"main.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
            );
            module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
            let module_requests = module.get_module_requests();
            check_eq!(1, module_requests.length(), c"1 == module_requests->Length()");
            let module_request_0 = module_requests.get(0).as_module_request();
            check!(
                TestWithIsolate::new_string(self, c"./foo.wasm".p())
                    .strict_equals(Local::from_local(module_request_0.get_specifier())),
                c"NewString(\"./foo.wasm\") ->StrictEquals(module_request_0->GetSpecifier())"
            );
            let _cmp = matches!(module_request_0.get_phase(), ModuleImportPhase::Source);
            rt::check!(_cmp, v8_fatal, c"v8::ModuleImportPhase::kSource == module_request_0->GetPhase()");
        }
        let wasm_module = Ptr::to(&mut WasmModuleObject::compile(
            TestWithIsolate::isolate(self),
            span::from_arr::<8>(MINIMAL_WASM_MODULE_BYTES.p()),
        ))
        .to_local_checked();
        WASM_MODULE_GLOBAL
            .p()
            .reset_with_isolate_2::<WasmModuleObject>(TestWithIsolate::isolate(self), wasm_module.p());
        // Instantiate using index-based callback
        check!(Ptr::to(&mut module.instantiate_module(self.context(), Some(resolve_module_by_index_unreachable_callback_plain), Some(resolve_source_by_index_callback_plain))).from_just_move(), c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback, ResolveSourceByIndexCallback) .FromJust()");
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        // Verify evaluation works
        let result = MaybeLocal::from_maybe_local(module.evaluate(self.context()));
        check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
        let promise = Local::<Promise>::cast(result.to_local_checked());
        check_eq_2!(promise.state(), c"promise->State() == v8::Promise::kFulfilled");
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        let mod_ = Ptr::to(
            &mut module
                .get_module_namespace(ModuleImportPhase::Evaluation)
                .as_()
                .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"mod".p()))),
        )
        .to_local_checked();
        check!(
            mod_.strict_equals(Local::from_local_object(WASM_MODULE_GLOBAL.p().get(TestWithIsolate::isolate(self)))),
            c"mod->StrictEquals(wasm_module_global.Get(isolate()))"
        );
        V8_FLAGS.js_source_phase_imports.set(prev_import_attributes);
        WASM_MODULE_GLOBAL.p().reset();
    }
}

pub static MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_module_instantiation_by_index_with_source_test_test_info() {
    *MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleInstantiationByIndexWithSource".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1599)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1599), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1599), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestModuleInstantiationByIndexWithSourceTest>(TestFactoryImpl::<ModuleTestModuleInstantiationByIndexWithSourceTest>::new_module_test_module_instantiation_by_index_with_source_test())).0).release().cast())
    };
}

impl ModuleTestModuleInstantiationByIndexWithSourceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_MODULE_INSTANTIATION_BY_INDEX_WITH_SOURCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestModuleInstantiationByIndexWithSourceTestVtable {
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
pub struct ModuleTestSourceTextModuleGetResourceNameTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestSourceTextModuleGetResourceNameTest, base: TestWithContext);

impl ModuleTestSourceTextModuleGetResourceNameTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let resource_name = TestWithIsolate::new_string(self, c"test-module.js".p());
        let source_text = TestWithIsolate::new_string(self, c"export const x = 42;".p());
        let origin = module_origin(Local::from_local(resource_name), TestWithIsolate::isolate(self));
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        // get_resource_name should work in all module states
        check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Ptr::to(&mut module.instantiate_module(
                self.context(),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        Ptr::to(&mut module.evaluate(self.context())).to_local_checked();
        check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_source_text_module_get_resource_name_test_test_info() {
    *MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"SourceTextModuleGetResourceName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1659)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1659), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1659), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestSourceTextModuleGetResourceNameTest>(TestFactoryImpl::<ModuleTestSourceTextModuleGetResourceNameTest>::new_module_test_source_text_module_get_resource_name_test())).0).release().cast())
    };
}

impl ModuleTestSourceTextModuleGetResourceNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestSourceTextModuleGetResourceNameTestVtable {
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
pub struct ModuleTestSourceTextModuleGetResourceNameNonStringTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestSourceTextModuleGetResourceNameNonStringTest, base: TestWithContext);

impl ModuleTestSourceTextModuleGetResourceNameNonStringTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let resource_name = Local::<Value>::from_local_primitive(undefined(TestWithIsolate::isolate(self)));
        let source_text = TestWithIsolate::new_string(self, c"export const x = 42;".p());
        let origin = module_origin(resource_name, TestWithIsolate::isolate(self));
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        // get_resource_name should work in all module states
        check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(resource_name),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Ptr::to(&mut module.instantiate_module(
                self.context(),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(resource_name),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        Ptr::to(&mut module.evaluate(self.context())).to_local_checked();
        check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(resource_name),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_NON_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_source_text_module_get_resource_name_non_string_test_test_info() {
    *MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_NON_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"SourceTextModuleGetResourceNameNonString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1685)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1685), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1685), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestSourceTextModuleGetResourceNameNonStringTest>(TestFactoryImpl::<ModuleTestSourceTextModuleGetResourceNameNonStringTest>::new_module_test_source_text_module_get_resource_name_non_string_test())).0).release().cast())
    };
}

impl ModuleTestSourceTextModuleGetResourceNameNonStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_NON_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestSourceTextModuleGetResourceNameNonStringTestVtable {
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
pub struct ModuleTestSourceTextModuleGetResourceNameInErrorTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestSourceTextModuleGetResourceNameInErrorTest, base: TestWithContext);

impl ModuleTestSourceTextModuleGetResourceNameInErrorTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let resource_name = TestWithIsolate::new_string(self, c"test-module.js".p());
        let source_text = TestWithIsolate::new_string(self, c"throw new Error('module error');".p());
        let origin = module_origin(Local::from_local(resource_name), TestWithIsolate::isolate(self));
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(source_text, origin.p(), Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Ptr::to(&mut module.instantiate_module(
                self.context(),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        Ptr::to(&mut module.evaluate(self.context())).to_local_checked();
        let _cmp = matches!(module.get_status(), ModuleStatus::Errored);
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_source_text_module_get_resource_name_in_error_test_test_info() {
    *MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"SourceTextModuleGetResourceNameInError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1711)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1711), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1711), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestSourceTextModuleGetResourceNameInErrorTest>(TestFactoryImpl::<ModuleTestSourceTextModuleGetResourceNameInErrorTest>::new_module_test_source_text_module_get_resource_name_in_error_test())).0).release().cast())
    };
}

impl ModuleTestSourceTextModuleGetResourceNameInErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_SOURCE_TEXT_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestSourceTextModuleGetResourceNameInErrorTestVtable {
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
pub struct ModuleTestSyntheticModuleGetResourceNameTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestSyntheticModuleGetResourceNameTest, base: TestWithContext);

impl ModuleTestSyntheticModuleGetResourceNameTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let resource_name = TestWithIsolate::new_string(self, c"synthetic-module".p());
        let module = Module::create_synthetic_module(
            TestWithIsolate::isolate(self),
            resource_name,
            Ptr::to(&mut span::<Local<String>>::new()),
            Some(|context: usize, module: usize| -> MaybeLocal<Promise> {
                let context: Local<Context> = rt::same_bytes(context);
                rt::same_bytes::<_, Local<Module>>(module);
                // Do nothing.
                let resolver = Ptr::to(&mut PromiseResolver::make(context)).to_local_checked();
                resolver.resolve(context, Local::from_local_primitive(undefined(Isolate::get_current()))).to_checked();
                MaybeLocal::from_local(resolver.get_promise())
            }),
            Local::new(),
        );
        // get_resource_name should work in all module states
        check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Ptr::to(&mut module.instantiate_module(
                self.context(),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        Ptr::to(&mut module.evaluate(self.context())).to_local_checked();
        check_eq_5!(module.get_status(), c"Module::kEvaluated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_synthetic_module_get_resource_name_test_test_info() {
    *MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"SyntheticModuleGetResourceName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1736)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1736), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1736), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestSyntheticModuleGetResourceNameTest>(TestFactoryImpl::<ModuleTestSyntheticModuleGetResourceNameTest>::new_module_test_synthetic_module_get_resource_name_test())).0).release().cast())
    };
}

impl ModuleTestSyntheticModuleGetResourceNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestSyntheticModuleGetResourceNameTestVtable {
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
pub struct ModuleTestSyntheticModuleGetResourceNameInErrorTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestSyntheticModuleGetResourceNameInErrorTest, base: TestWithContext);

impl ModuleTestSyntheticModuleGetResourceNameInErrorTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let resource_name = TestWithIsolate::new_string(self, c"synthetic-module".p());
        let module = Module::create_synthetic_module(
            TestWithIsolate::isolate(self),
            resource_name,
            Ptr::to(&mut span::<Local<String>>::new()),
            Some(|context: usize, module: usize| -> MaybeLocal<Promise> {
                rt::same_bytes::<_, Local<Context>>(context);
                rt::same_bytes::<_, Local<Module>>(module);
                // Throw an error.
                let isolate = Isolate::get_current();
                isolate.throw_exception(Local::from_local(String::new_from_utf8_literal_with_type::<23, 23>(
                    isolate,
                    Ptr::new(rt::literal(b"synthetic module error\0")),
                    NewStringType::Normal,
                )));
                MaybeLocal::<Promise>::new()
            }),
            Local::new(),
        );
        check_eq!(module.get_status(), c"Module::kUninstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        check!(
            Ptr::to(&mut module.instantiate_module(
                self.context(),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            ))
            .from_just_move(),
            c"module ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        check_eq_3!(module.get_status(), c"Module::kInstantiated == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        check!(module.evaluate(self.context()).is_empty(), c"module->Evaluate(context()).IsEmpty()");
        let _cmp = matches!(module.get_status(), ModuleStatus::Errored);
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == module->GetStatus()");
        check!(
            module.get_resource_name().strict_equals(Local::from_local(resource_name)),
            c"module->GetResourceName()->StrictEquals(resource_name)"
        );
    }
}

pub static MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_synthetic_module_get_resource_name_in_error_test_test_info() {
    *MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"SyntheticModuleGetResourceNameInError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1766)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1766), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1766), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestSyntheticModuleGetResourceNameInErrorTest>(TestFactoryImpl::<ModuleTestSyntheticModuleGetResourceNameInErrorTest>::new_module_test_synthetic_module_get_resource_name_in_error_test())).0).release().cast())
    };
}

impl ModuleTestSyntheticModuleGetResourceNameInErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_SYNTHETIC_MODULE_GET_RESOURCE_NAME_IN_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestSyntheticModuleGetResourceNameInErrorTestVtable {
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

pub static GLOBAL_USE_COUNTS: rt::Global<Ptr<i32>> = rt::Global::new(Ptr::null());

pub unsafe fn mock_use_counter_callback(isolate: Ptr<Isolate>, feature: UseCounterFeature) {
    let p = (*GLOBAL_USE_COUNTS.p()).offset(feature as isize);
    *p.m() = (*p).wrapping_add(1);
}

pub unsafe fn mock_use_counter_callback_plain(p0: *mut Isolate, p1: u32) {
    mock_use_counter_callback(Ptr::new(p0), UseCounterFeature::from_raw(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestExportStarMissingDefaultUseCounterTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestExportStarMissingDefaultUseCounterTest, base: TestWithContext);

impl ModuleTestExportStarMissingDefaultUseCounterTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
            [0; UseCounterFeature::UseCounterFeatureCount as usize];
        *GLOBAL_USE_COUNTS.p().m() = use_counts.p().cast();
        TestWithIsolate::isolate(self).set_use_counter_callback(Some(mock_use_counter_callback_plain));
        let namespace = move |source_text: Ptr<i8>| -> Local<Object> {
            let origin = module_origin(
                Local::from_local(TestWithIsolate::new_string(self, c"file.js".p())),
                TestWithIsolate::isolate(self),
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(self, source_text),
                    origin.p(),
                    Ptr::null(),
                    Ptr::null()
                )
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check!(
                Ptr::to(&mut module.instantiate_module_2(
                    self.context(),
                    Some(compile_specifier_as_module_resolve_callback_plain),
                    None
                ))
                .from_just_move(),
                c"module ->InstantiateModule(context(), CompileSpecifierAsModuleResolveCallback) .FromJust()"
            );
            Ptr::to(&mut module.evaluate(self.context())).to_local_checked();
            Ptr::to(&mut module.get_module_namespace(ModuleImportPhase::Evaluation).to_object(self.context()))
                .to_local_checked()
        };
        let get = move |ns: Local<Object>, name: Ptr<i8>| {
            Ptr::to(&mut ns.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, name))))
                .to_local_checked()
        };
        let star: Local<Object> = namespace(c"export * from 'export default 1; export const a = 2;';".p());
        check!(get(star, c"default".p()).is_undefined(), c"Get(star, \"default\")->IsUndefined()");
        check_eq!(1, use_counts[187], c"1 == use_counts[kCounter]");
        // Non-default export
        use_counts[187] = 0;
        check!(get(star, c"missing".p()).is_undefined(), c"Get(star, \"missing\")->IsUndefined()");
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // Explicit default export
        use_counts[187] = 0;
        let own_default: Local<Object> = namespace(c"export * from 'export default 1;'; export default 2;".p());
        check!(!get(own_default, c"default".p()).is_undefined(), c"!Get(own_default, \"default\")->IsUndefined()");
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // No `export * from`
        use_counts[187] = 0;
        let no_star: Local<Object> = namespace(c"export const a = 1;".p());
        check!(get(no_star, c"default".p()).is_undefined(), c"Get(no_star, \"default\")->IsUndefined()");
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // `export * as ns from` is not `export * from`
        use_counts[187] = 0;
        let star_as: Local<Object> = namespace(c"export * as ns from 'export default 1;';".p());
        check!(get(star_as, c"default".p()).is_undefined(), c"Get(star_as, \"default\")->IsUndefined()");
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // `export {a} from` is not `export * from`
        use_counts[187] = 0;
        let indirect: Local<Object> = namespace(c"export {a} from 'export const a = 1;';".p());
        check!(get(indirect, c"default".p()).is_undefined(), c"Get(indirect, \"default\")->IsUndefined()");
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // A synthetic module (e.g. a JSON module) has no `export * from`.
        use_counts[187] = 0;
        let synthetic = Module::create_synthetic_module(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"synthetic".p()),
            Ptr::to(&mut span::<Local<String>>::new()),
            Some(|context: usize, module: usize| -> MaybeLocal<Promise> {
                let context: Local<Context> = rt::same_bytes(context);
                rt::same_bytes::<_, Local<Module>>(module);
                let resolver = Ptr::to(&mut PromiseResolver::make(context)).to_local_checked();
                resolver.resolve(context, Local::from_local_primitive(undefined(Isolate::get_current()))).to_checked();
                MaybeLocal::from_local(resolver.get_promise())
            }),
            Local::new(),
        );
        check!(
            Ptr::to(&mut synthetic.instantiate_module(
                self.context(),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            ))
            .from_just_move(),
            c"synthetic ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        Ptr::to(&mut synthetic.evaluate(self.context())).to_local_checked();
        let synthetic_ns =
            Ptr::to(&mut synthetic.get_module_namespace(ModuleImportPhase::Evaluation).to_object(self.context()))
                .to_local_checked();
        check!(get(synthetic_ns, c"default".p()).is_undefined(), c"Get(synthetic_ns, \"default\")->IsUndefined()");
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // `ns.default` access in the module code itself
        use_counts[187] = 0;
        let direct: Local<Object> = namespace(
            c"import * as ns from 'export * from \"export default 1;\";';export const result = ns.default;".p(),
        );
        check!(get(direct, c"result".p()).is_undefined(), c"Get(direct, \"result\")->IsUndefined()");
        check_eq!(1, use_counts[187], c"1 == use_counts[kCounter]");
        // Computed property access
        use_counts[187] = 0;
        let computed: Local<Object> = namespace(
            c"import * as ns from 'export * from \"export default 1;\";';export const result = ns['defa' + 'ult'];".p(),
        );
        check!(get(computed, c"result".p()).is_undefined(), c"Get(computed, \"result\")->IsUndefined()");
        check_le!(1, use_counts[187], c"1 <= use_counts[kCounter]");
        // `"default" in`
        use_counts[187] = 0;
        let has: Local<Object> = namespace(
            c"import * as ns from 'export * from \"export default 1;\";';export const result = 'default' in ns;".p(),
        );
        check!(get(has, c"result".p()).is_false(), c"Get(has, \"result\")->IsFalse()");
        check_le!(1, use_counts[187], c"1 <= use_counts[kCounter]");
        // `"other" in`
        use_counts[187] = 0;
        let has_other: Local<Object> = namespace(
            c"import * as ns from 'export * from \"export default 1;\";';export const result = 'missing' in ns;".p(),
        );
        check!(get(has_other, c"result".p()).is_false(), c"Get(has_other, \"result\")->IsFalse()");
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // `"default" in` but with no `export * from`
        use_counts[187] = 0;
        let has_no_star: Local<Object> =
            namespace(c"import * as ns from 'export const a = 1;';export const result = 'default' in ns;".p());
        check!(get(has_no_star, c"result".p()).is_false(), c"Get(has_no_star, \"result\")->IsFalse()");
        check_eq!(0, use_counts[187], c"0 == use_counts[kCounter]");
        // On the prototype chain
        use_counts[187] = 0;
        let proto: Local<Object> = namespace(c"import * as ns from 'export * from \"export default 1;\";';export const result = Object.create(ns).default;".p());
        check!(get(proto, c"result".p()).is_undefined(), c"Get(proto, \"result\")->IsUndefined()");
        check_le!(1, use_counts[187], c"1 <= use_counts[kCounter]");
        *GLOBAL_USE_COUNTS.p().m() = Ptr::null();
    }
}

pub static MODULE_TEST_EXPORT_STAR_MISSING_DEFAULT_USE_COUNTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_export_star_missing_default_use_counter_test_test_info() {
    *MODULE_TEST_EXPORT_STAR_MISSING_DEFAULT_USE_COUNTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExportStarMissingDefaultUseCounter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1802)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1802), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1802), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestExportStarMissingDefaultUseCounterTest>(TestFactoryImpl::<ModuleTestExportStarMissingDefaultUseCounterTest>::new_module_test_export_star_missing_default_use_counter_test())).0).release().cast())
    };
}

impl ModuleTestExportStarMissingDefaultUseCounterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_EXPORT_STAR_MISSING_DEFAULT_USE_COUNTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestExportStarMissingDefaultUseCounterTestVtable {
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
    MaybeLocal::from_local(DEFERRED_THROWING_DEPENDENCY.p().get(Isolate::get_current()))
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
    if !matches!(message.get_event(), PromiseRejectEvent::PromiseRejectWithNoHandler) {
        return;
    }
    *DEFERRED_REJECTIONS_REPORTED.p().m() = (*DEFERRED_REJECTIONS_REPORTED.p()).wrapping_add(1);
    let isolate = Isolate::get_current();
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    Exception::error(
        String::new_from_utf8_literal_with_type::<9, 9>(
            isolate,
            Ptr::new(rt::literal(b"rejected\0")),
            NewStringType::Normal,
        ),
        Local::new(),
    );
}

/// An API callback that stringifies its argument. Calling it leaves an
/// API callback exit frame on the stack for the stack walk above to summarize.
pub unsafe fn stringify_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    let mut unused = Local::<String>::new();
    // Deliberately ignore failure: the point is that ToString evaluates the
    // deferred module, which throws.
    info.index(0).to_string(Isolate::get_current().get_current_context()).to_local(unused.p());
}

pub unsafe fn stringify_callback_plain(p0: *const FunctionCallbackInfo<Value>) { stringify_callback(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestDeferredModuleRejectionInsideApiCallbackTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestDeferredModuleRejectionInsideApiCallbackTest, base: TestWithContext);

impl ModuleTestDeferredModuleRejectionInsideApiCallbackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(defer_imports = FlagScope::<bool>::construct(V8_FLAGS.p().js_defer_import_eval.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        *DEFERRED_REJECTIONS_REPORTED.p().m() = 0;
        TestWithIsolate::isolate(self).set_promise_reject_callback(Some(record_rejection_and_build_error));
        // Install the API callback as a global function.
        let tmpl = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            Some(stringify_callback_plain),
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
        check!(Ptr::to(&mut self.context().global().set(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"stringify".p())), Local::from_local_function(Ptr::to(&mut tmpl.get_function(self.context())).to_local_checked()))).from_just_move(), c"context() ->Global() ->Set(context(), NewString(\"stringify\"), tmpl->GetFunction(context()).ToLocalChecked()) .FromJust()");
        // The dependency throws a primitive, so the rejection value is not already a
        // native Error and the host hook has to fabricate one.
        let dependency_origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"dependency.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            dependency_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, c"throw 123;".p()),
                dependency_origin.p(),
                Ptr::null(),
                Ptr::null()
            )
        );
        let dependency = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            dependency_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        DEFERRED_THROWING_DEPENDENCY.p().reset_with_isolate(TestWithIsolate::isolate(self), dependency.p());
        let origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"test.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::with_origin(TestWithIsolate::new_string(self, c"import defer * as ns from 'dependency.js';\nglobalThis.threw = false;\ntry { stringify(ns); } catch (e) { globalThis.threw = e; }\n".p()), origin.p(), Ptr::null(), Ptr::null()));
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(
            Ptr::to(&mut module.instantiate_module_2(
                self.context(),
                Some(resolve_deferred_throwing_dependency_plain),
                None
            ))
            .from_just_move(),
            c"module->InstantiateModule(context(), ResolveDeferredThrowingDependency) .FromJust()"
        );
        {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(!module.evaluate(self.context()).is_empty(), c"!module->Evaluate(context()).IsEmpty()");
            check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        }
        // The rejection reached the host hook...
        check_eq!(1, *DEFERRED_REJECTIONS_REPORTED.p(), c"1 == deferred_rejections_reported");
        // ...the deferred module ran and is errored...
        let _cmp = matches!(dependency.get_status(), ModuleStatus::Errored);
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == dependency->GetStatus()");
        // ...and the exception surfaced to JS through the API callback unchanged.
        let threw = Ptr::to(
            &mut self
                .context()
                .global()
                .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"threw".p()))),
        )
        .to_local_checked();
        check!(threw.is_number(), c"threw->IsNumber()");
        let _cmp = 123.0 == threw.as_number().value();
        rt::check!(_cmp, v8_fatal, c"123 == threw.As<v8::Number>()->Value()");
        DEFERRED_THROWING_DEPENDENCY.p().reset();
        TestWithIsolate::isolate(self).set_promise_reject_callback(None);
    }
}

pub static MODULE_TEST_DEFERRED_MODULE_REJECTION_INSIDE_API_CALLBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_module_test_deferred_module_rejection_inside_api_callback_test_test_info() {
    *MODULE_TEST_DEFERRED_MODULE_REJECTION_INSIDE_API_CALLBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeferredModuleRejectionInsideApiCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1974)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1974), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 1974), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestDeferredModuleRejectionInsideApiCallbackTest>(TestFactoryImpl::<ModuleTestDeferredModuleRejectionInsideApiCallbackTest>::new_module_test_deferred_module_rejection_inside_api_callback_test())).0).release().cast())
    };
}

impl ModuleTestDeferredModuleRejectionInsideApiCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_DEFERRED_MODULE_REJECTION_INSIDE_API_CALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestDeferredModuleRejectionInsideApiCallbackTestVtable {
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
    MaybeLocal::from_local(ERRORED_SYNTHETIC_DEPENDENCY.p().get(Isolate::get_current()))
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
    if matches!(message.get_event(), PromiseRejectEvent::PromiseRejectWithNoHandler) {
        *SYNTHETIC_UNHANDLED_REJECTIONS.p().m() = (*SYNTHETIC_UNHANDLED_REJECTIONS.p()).wrapping_add(1);
    } else if matches!(message.get_event(), PromiseRejectEvent::PromiseHandlerAddedAfterReject) {
        *SYNTHETIC_UNHANDLED_REJECTIONS.p().m() = (*SYNTHETIC_UNHANDLED_REJECTIONS.p()).wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTestErroredSyntheticModuleDependencyTest {
    pub base: TestWithContext,
}

rt::derives!(ModuleTestErroredSyntheticModuleDependencyTest, base: TestWithContext);

impl ModuleTestErroredSyntheticModuleDependencyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(defer_imports = FlagScope::<bool>::construct(V8_FLAGS.p().js_defer_import_eval.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        *SYNTHETIC_UNHANDLED_REJECTIONS.p().m() = 0;
        TestWithIsolate::isolate(self).set_promise_reject_callback(Some(count_synthetic_unhandled_rejections));
        let mut export_name = TestWithIsolate::new_string(self, c"x".p());
        let synthetic = Module::create_synthetic_module(
            TestWithIsolate::isolate(self),
            TestWithIsolate::new_string(self, c"errored_synthetic".p()),
            Ptr::to(&mut span::with_first(export_name.p(), 1)),
            Some(|context: usize, module: usize| -> MaybeLocal<Promise> {
                let context: Local<Context> = rt::same_bytes(context);
                let module: Local<Module> = rt::same_bytes(module);
                let isolate = Isolate::get_current();
                // Re-entrantly evaluating a Evaluating synthetic module via its
                // deferred namespace must fail ready_for_sync_execution with a type_error.
                {
                    rt::object!(reentrant_catch = TryCatch::construct(isolate));
                    let deferred_ns = module.get_module_namespace(ModuleImportPhase::Defer).as_();
                    check!(
                        deferred_ns
                            .get(
                                context,
                                Local::from_local(String::new_from_utf8_literal_with_type::<2, 2>(
                                    isolate,
                                    Ptr::new(rt::literal(b"x\0")),
                                    NewStringType::Normal
                                ))
                            )
                            .is_empty(),
                        c"deferred_ns ->Get(context, String::NewFromUtf8Literal(isolate, \"x\")) .IsEmpty()"
                    );
                    check!(reentrant_catch.has_caught(), c"reentrant_catch.HasCaught()");
                }
                isolate.throw_exception(Exception::error(
                    String::new_from_utf8_literal_with_type::<21, 21>(
                        isolate,
                        Ptr::new(rt::literal(b"synthetic eval error\0")),
                        NewStringType::Normal,
                    ),
                    Local::new(),
                ));
                MaybeLocal::<Promise>::new()
            }),
            Local::new(),
        );
        check!(
            Ptr::to(&mut synthetic.instantiate_module(
                self.context(),
                Some(resolve_module_by_index_unreachable_callback_plain),
                None
            ))
            .from_just_move(),
            c"synthetic ->InstantiateModule(context(), ResolveModuleByIndexUnreachableCallback) .FromJust()"
        );
        {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(synthetic.evaluate(self.context()).is_empty(), c"synthetic->Evaluate(context()).IsEmpty()");
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        }
        let _cmp = matches!(synthetic.get_status(), ModuleStatus::Errored);
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == synthetic->GetStatus()");
        check_eq!(0, *SYNTHETIC_UNHANDLED_REJECTIONS.p(), c"0 == synthetic_unhandled_rejections");
        ERRORED_SYNTHETIC_DEPENDENCY.p().reset_with_isolate(TestWithIsolate::isolate(self), synthetic.p());
        let origin = module_origin(
            Local::from_local(TestWithIsolate::new_string(self, c"importer.js".p())),
            TestWithIsolate::isolate(self),
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, c"import 'errored_synthetic';\n".p()),
                origin.p(),
                Ptr::null(),
                Ptr::null()
            )
        );
        let importer = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(
            Ptr::to(&mut importer.instantiate_module_2(
                self.context(),
                Some(resolve_errored_synthetic_dependency_plain),
                None
            ))
            .from_just_move(),
            c"importer->InstantiateModule(context(), ResolveErroredSyntheticDependency) .FromJust()"
        );
        let eval_result =
            Local::<Value>::from_local_promise(Ptr::to(&mut importer.evaluate(self.context())).to_local_checked());
        let promise = eval_result.as_promise();
        let _cmp = matches!(importer.get_status(), ModuleStatus::Errored);
        rt::check!(_cmp, v8_fatal, c"Module::kErrored == importer->GetStatus()");
        let _cmp = matches!(promise.state(), PromiseState::Rejected);
        rt::check!(_cmp, v8_fatal, c"Promise::kRejected == promise->State()");
        let _cmp = cmp_eq_impl_value(Ptr::to(&mut synthetic.get_exception()), Ptr::to(&mut importer.get_exception()));
        rt::check!(_cmp, v8_fatal, c"synthetic->GetException() == importer->GetException()");
        // Only the outer importer's top-level capability remains unhandled;
        // evaluate_module_sync marks the synthetic module's capability as handled when
        // converting its rejection into a throw.
        check_eq!(1, *SYNTHETIC_UNHANDLED_REJECTIONS.p(), c"1 == synthetic_unhandled_rejections");
        // Re-evaluating the errored synthetic module returns the cached capability
        // without materializing a second rejected promise.
        let synthetic_promise = Ptr::to(&mut synthetic.evaluate(self.context())).to_local_checked().as__2();
        let _cmp = matches!(synthetic_promise.state(), PromiseState::Rejected);
        rt::check!(_cmp, v8_fatal, c"Promise::kRejected == synthetic_promise->State()");
        let _cmp = cmp_eq_impl_value(Ptr::to(&mut synthetic.get_exception()), Ptr::to(&mut synthetic_promise.result()));
        rt::check!(_cmp, v8_fatal, c"synthetic->GetException() == synthetic_promise->Result()");
        check_eq!(1, *SYNTHETIC_UNHANDLED_REJECTIONS.p(), c"1 == synthetic_unhandled_rejections");
        ERRORED_SYNTHETIC_DEPENDENCY.p().reset();
        TestWithIsolate::isolate(self).set_promise_reject_callback(None);
    }
}

pub static MODULE_TEST_ERRORED_SYNTHETIC_MODULE_DEPENDENCY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_module_test_errored_synthetic_module_dependency_test_test_info() {
    *MODULE_TEST_ERRORED_SYNTHETIC_MODULE_DEPENDENCY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"ErroredSyntheticModuleDependency".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/modules-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2048)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 2048), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/modules-unittest.cc".p(), 2048), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrModuleTestErroredSyntheticModuleDependencyTest>(TestFactoryImpl::<ModuleTestErroredSyntheticModuleDependencyTest>::new_module_test_errored_synthetic_module_dependency_test())).0).release().cast())
    };
}

impl ModuleTestErroredSyntheticModuleDependencyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MODULE_TEST_ERRORED_SYNTHETIC_MODULE_DEPENDENCY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ModuleTestErroredSyntheticModuleDependencyTestVtable {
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
