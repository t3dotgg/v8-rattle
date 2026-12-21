// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tasks/background-compile-task-unittest.cc

use std::ptr;
use crate::include::v8_platform::{Task, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrBackgroundCompileTaskTestCompileAndRunTest, UniquePtrBackgroundCompileTaskTestCompileFailureTest,
    UniquePtrBackgroundCompileTaskTestCompileOnBackgroundThreadTest, UniquePtrBackgroundCompileTaskTestConstructTest,
    UniquePtrBackgroundCompileTaskTestEagerInnerFunctionsTest,
    UniquePtrBackgroundCompileTaskTestLazyInnerFunctionsTest, UniquePtrBackgroundCompileTaskTestSyntaxErrorTest,
    allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::base::logging::{check_not_null, check_null};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::compiler::{BackgroundCompileTask, ClearExceptionFlag, Compiler};
use crate::src::common::globals::js_parameter_count;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle_2, handle};
use crate::src::init::v8::V8;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_181_VALUE;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_background_compile_task_test;
use crate::test_::unittests::test_helpers::{
    ScriptResource, create_shared_function_info, source_character_stream_for_shared,
};
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_false_2, assert_true, assert_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest {
    pub base: TestWithNativeContext,
    pub allocator: Ptr<AccountingAllocator>,
}

rt::derives!(BackgroundCompileTaskTest, base: TestWithNativeContext);

impl BackgroundCompileTaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BACKGROUND_COMPILE_TASK_TEST_VTABLE));
        self.m().allocator = self.isolate().allocator();
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        check_null!(*SAVE_FLAGS.p(), c"(save_flags_) == nullptr");
        let p = rt::operator_new(size_of::<SaveFlags>()).cast::<SaveFlags>();
        p.construct();
        *SAVE_FLAGS.p().m() = p;
    }

    #[inline]
    pub unsafe fn tear_down_test_suite() {
        check_not_null!(*SAVE_FLAGS.p(), c"(save_flags_) != nullptr");
        let p = *SAVE_FLAGS.p();
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
        *SAVE_FLAGS.p().m() = Ptr::null();
    }

    #[inline]
    pub unsafe fn new_background_compile_task(
        &self,
        isolate: Ptr<Isolate>,
        shared: Handle_2<SharedFunctionInfo>,
    ) -> Ptr<BackgroundCompileTask> {
        let p = rt::operator_new(size_of::<BackgroundCompileTask>()).cast::<BackgroundCompileTask>();
        p.construct(
            isolate,
            shared,
            source_character_stream_for_shared(isolate, DirectHandle::from_handle(shared)),
            isolate.counters().worker_thread_runtime_call_stats(),
            isolate.counters().compile_function_on_background(),
            V8_FLAGS.stack_size.to_value(),
        );
        p
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_VTABLE: rt::Const<(rt::VTable<BackgroundCompileTaskTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BackgroundCompileTaskTestVtable {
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

pub static SAVE_FLAGS: rt::Global<Ptr<SaveFlags>> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestConstructTest {
    pub base: BackgroundCompileTaskTest,
}

rt::derives!(BackgroundCompileTaskTestConstructTest, base: BackgroundCompileTaskTest);

impl BackgroundCompileTaskTestConstructTest {
    pub unsafe fn test_body(&self) {
        let shared = create_shared_function_info(self.isolate(), Ptr::null());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"shared->is_compiled()",
            71
        );
        let _task = rt::scoped(unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_ptr(
            self.new_background_compile_task(self.isolate(), shared),
        ));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackgroundCompileTaskTest".p(), rt::zeroed!(allocator<i8>))).0), c"Construct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 68)).0), get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 68), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 68), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackgroundCompileTaskTestConstructTest>(TestFactoryImpl::<BackgroundCompileTaskTestConstructTest>::new_background_compile_task_test_construct_test())).0).release().cast())
    };
}

impl BackgroundCompileTaskTestConstructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackgroundCompileTaskTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKGROUND_COMPILE_TASK_TEST_CONSTRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackgroundCompileTaskTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestConstructTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestConstructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_CONSTRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestConstructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundCompileTaskTestConstructTestVtable {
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
pub struct BackgroundCompileTaskTestSyntaxErrorTest {
    pub base: BackgroundCompileTaskTest,
}

rt::derives!(BackgroundCompileTaskTestSyntaxErrorTest, base: BackgroundCompileTaskTest);

impl BackgroundCompileTaskTestSyntaxErrorTest {
    pub unsafe fn test_body(&self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(c"^^^".p(), 3, js_parameter_count(0) as u16),
        );
        let shared = create_shared_function_info(self.isolate(), script);
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_ptr(self.new_background_compile_task(self.isolate(), shared)));
        task.run_on_main_thread(self.isolate());
        assert_false!(
            Compiler::finalize_background_compile_task(task.get(), self.isolate(), ClearExceptionFlag::KEEP_EXCEPTION),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)",
            86
        );
        assert_true!(
            self.isolate().has_exception(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"isolate()->has_exception()",
            87
        );
        self.isolate().clear_exception();
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_SYNTAX_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_syntax_error_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_SYNTAX_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackgroundCompileTaskTest".p(), rt::zeroed!(allocator<i8>))).0), c"SyntaxError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 76)).0), get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 76), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 76), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackgroundCompileTaskTestSyntaxErrorTest>(TestFactoryImpl::<BackgroundCompileTaskTestSyntaxErrorTest>::new_background_compile_task_test_syntax_error_test())).0).release().cast())
    };
}

impl BackgroundCompileTaskTestSyntaxErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackgroundCompileTaskTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKGROUND_COMPILE_TASK_TEST_SYNTAX_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackgroundCompileTaskTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestSyntaxErrorTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_SYNTAX_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestSyntaxErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundCompileTaskTestSyntaxErrorTestVtable {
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
pub struct BackgroundCompileTaskTestCompileAndRunTest {
    pub base: BackgroundCompileTaskTest,
}

rt::derives!(BackgroundCompileTaskTestCompileAndRunTest, base: BackgroundCompileTaskTest);

impl BackgroundCompileTaskTestCompileAndRunTest {
    pub unsafe fn test_body(&self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(RAW_SCRIPT.p().cast(), 128, js_parameter_count(0) as u16),
        );
        let f = self.run_js_external_one_byte_string_resource(script.cast());
        let shared = handle::<_, Handle_2<SharedFunctionInfo>>(f.shared(), self.isolate());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"shared->is_compiled()",
            106
        );
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_ptr(self.new_background_compile_task(self.isolate(), shared)));
        task.run_on_main_thread(self.isolate());
        assert_true!(
            Compiler::finalize_background_compile_task(task.get(), self.isolate(), ClearExceptionFlag::KEEP_EXCEPTION),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)",
            112
        );
        assert_true!(
            shared.is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"shared->is_compiled()",
            113
        );
        let value = cast::<Smi, Object, _, TaggedSmi>(self.run_js(c"f(100);".p()).deref_object());
        assert_true_2!(
            value.eq(Smi::from_int(160).base),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"value == Smi::FromInt(160)",
            116
        );
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_AND_RUN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_compile_and_run_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_COMPILE_AND_RUN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackgroundCompileTaskTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileAndRun".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 92)).0), get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 92), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 92), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackgroundCompileTaskTestCompileAndRunTest>(TestFactoryImpl::<BackgroundCompileTaskTestCompileAndRunTest>::new_background_compile_task_test_compile_and_run_test())).0).release().cast())
    };
}

pub static RAW_SCRIPT: rt::Const<[i8; 129]> = rt::Const::new(rt::chars(b"function g() {\n  f = function(a) {\n        for (var i = 0; i < 3; i++) { a += 20; }\n        return a;\n      }\n  return f;\n}\ng();"));

impl BackgroundCompileTaskTestCompileAndRunTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackgroundCompileTaskTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKGROUND_COMPILE_TASK_TEST_COMPILE_AND_RUN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackgroundCompileTaskTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileAndRunTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_AND_RUN_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestCompileAndRunTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundCompileTaskTestCompileAndRunTestVtable {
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
pub struct BackgroundCompileTaskTestCompileFailureTest {
    pub base: BackgroundCompileTaskTest,
}

rt::derives!(BackgroundCompileTaskTestCompileFailureTest, base: BackgroundCompileTaskTest);

impl BackgroundCompileTaskTestCompileFailureTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, raw_script = string::with_value(c"() { var a = ".p(), rt::zeroed!(allocator<i8>)));
        for _ in 0..10000i32 {
            // TODO(leszeks): Figure out a more "unit-test-y" way of forcing an analysis
            // failure than a binop stack overflow.

            // Alternate + and - to avoid n-ary operation nodes.
            raw_script.add_assign_2(c"'x' + 'x' - ".p());
        }
        raw_script.add_assign_2(c" 'x'; }".p());
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(raw_script.c_str(), rt::strlen(raw_script.c_str()), js_parameter_count(0) as u16),
        );
        let shared = create_shared_function_info(self.isolate(), script);
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_ptr(self.new_background_compile_task(self.isolate(), shared)));
        task.run_on_main_thread(self.isolate());
        assert_false!(
            Compiler::finalize_background_compile_task(task.get(), self.isolate(), ClearExceptionFlag::KEEP_EXCEPTION),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)",
            138
        );
        assert_true!(
            self.isolate().has_exception(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"isolate()->has_exception()",
            139
        );
        self.isolate().clear_exception();
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_FAILURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_compile_failure_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_COMPILE_FAILURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackgroundCompileTaskTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileFailure".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 119)).0), get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 119), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 119), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackgroundCompileTaskTestCompileFailureTest>(TestFactoryImpl::<BackgroundCompileTaskTestCompileFailureTest>::new_background_compile_task_test_compile_failure_test())).0).release().cast())
    };
}

impl BackgroundCompileTaskTestCompileFailureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackgroundCompileTaskTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKGROUND_COMPILE_TASK_TEST_COMPILE_FAILURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackgroundCompileTaskTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileFailureTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_FAILURE_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestCompileFailureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundCompileTaskTestCompileFailureTestVtable {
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
pub struct CompileTask {
    pub base: Task,
    pub task: Ptr<BackgroundCompileTask>,
    pub semaphore: Ptr<Semaphore>,
}

rt::derives!(CompileTask, base: Task);

impl CompileTask {
    #[inline]
    pub unsafe fn new(task: Ptr<BackgroundCompileTask>, semaphore: Ptr<Semaphore>) -> Self {
        let mut this = Self { base: Task::new(), task, semaphore };
        this.vptr = Ptr::new(rt::table!(COMPILE_TASK_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CompileTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Task::destroy(self); }

    #[inline]
    pub unsafe fn run(&self) {
        self.task.run();
        self.semaphore.signal();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileTaskVtable {
    pub destroy: unsafe fn(*mut CompileTask),
    pub delete: unsafe fn(*mut CompileTask),
    pub run: unsafe fn(*mut CompileTask),
}

pub static COMPILE_TASK_VTABLE: rt::Const<(rt::VTable<CompileTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileOnBackgroundThreadTest {
    pub base: BackgroundCompileTaskTest,
}

rt::derives!(BackgroundCompileTaskTestCompileOnBackgroundThreadTest, base: BackgroundCompileTaskTest);

impl BackgroundCompileTaskTestCompileOnBackgroundThreadTest {
    pub unsafe fn test_body(&self) {
        let raw_script = c"(a, b) {\n  var c = a + b;\n  function bar() { return b }\n  var d = { foo: 100, bar : bar() }\n  return bar;}".p();
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(raw_script, rt::strlen(raw_script), js_parameter_count(2) as u16),
        );
        let shared = create_shared_function_info(self.isolate(), script);
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_ptr(self.new_background_compile_task(self.isolate(), shared)));
        rt::object!(semaphore = Semaphore::construct(0));
        rt::scoped!(unique_ptr<CompileTask, default_delete<CompileTask>>, background_task = make_unique::<_, unique_ptr<CompileTask, default_delete<CompileTask>>>(CompileTask::new(task.get(), semaphore)));
        V8::get_current_platform().post_task_on_worker_thread(
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(background_task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_181_VALUE.p() }),
        );
        semaphore.wait();
        assert_true!(
            Compiler::finalize_background_compile_task(task.get(), self.isolate(), ClearExceptionFlag::KEEP_EXCEPTION),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)",
            184
        );
        assert_true_2!(
            shared.is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"shared->is_compiled()",
            185
        );
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_ON_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_compile_on_background_thread_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_COMPILE_ON_BACKGROUND_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackgroundCompileTaskTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileOnBackgroundThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 162)).0), get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 162), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 162), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackgroundCompileTaskTestCompileOnBackgroundThreadTest>(TestFactoryImpl::<BackgroundCompileTaskTestCompileOnBackgroundThreadTest>::new_background_compile_task_test_compile_on_background_thread_test())).0).release().cast())
    };
}

impl BackgroundCompileTaskTestCompileOnBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackgroundCompileTaskTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKGROUND_COMPILE_TASK_TEST_COMPILE_ON_BACKGROUND_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackgroundCompileTaskTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileOnBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub setup:
        unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_ON_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestCompileOnBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundCompileTaskTestCompileOnBackgroundThreadTestVtable {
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
pub struct BackgroundCompileTaskTestEagerInnerFunctionsTest {
    pub base: BackgroundCompileTaskTest,
}

rt::derives!(BackgroundCompileTaskTestEagerInnerFunctionsTest, base: BackgroundCompileTaskTest);

impl BackgroundCompileTaskTestEagerInnerFunctionsTest {
    pub unsafe fn test_body(&self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(TEST_BODY_RAW_SCRIPT.p().cast(), 158, js_parameter_count(0) as u16),
        );
        let f = self.run_js_external_one_byte_string_resource(script.cast());
        let shared = handle::<_, Handle_2<SharedFunctionInfo>>(f.shared(), self.isolate());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"shared->is_compiled()",
            203
        );
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_ptr(self.new_background_compile_task(self.isolate(), shared)));
        task.run_on_main_thread(self.isolate());
        assert_true!(
            Compiler::finalize_background_compile_task(task.get(), self.isolate(), ClearExceptionFlag::KEEP_EXCEPTION),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)",
            209
        );
        assert_true!(
            shared.is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"shared->is_compiled()",
            210
        );
        let e = <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(c"f();".p()));
        assert_true_2!(
            e.shared().is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"e->shared()->is_compiled()",
            214
        );
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_EAGER_INNER_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_eager_inner_functions_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_EAGER_INNER_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackgroundCompileTaskTest".p(), rt::zeroed!(allocator<i8>))).0), c"EagerInnerFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 188)).0), get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 188), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 188), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackgroundCompileTaskTestEagerInnerFunctionsTest>(TestFactoryImpl::<BackgroundCompileTaskTestEagerInnerFunctionsTest>::new_background_compile_task_test_eager_inner_functions_test())).0).release().cast())
    };
}

pub static TEST_BODY_RAW_SCRIPT: rt::Const<[i8; 159]> = rt::Const::new(rt::chars(b"function g() {\n  f = function() {\n    // Simulate an eager IIFE with brackets.\n     var e = (function () { return 42; });\n    return e;\n  }\n  return f;\n}\ng();"));

impl BackgroundCompileTaskTestEagerInnerFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackgroundCompileTaskTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKGROUND_COMPILE_TASK_TEST_EAGER_INNER_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackgroundCompileTaskTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestEagerInnerFunctionsTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_EAGER_INNER_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestEagerInnerFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundCompileTaskTestEagerInnerFunctionsTestVtable {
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
pub struct BackgroundCompileTaskTestLazyInnerFunctionsTest {
    pub base: BackgroundCompileTaskTest,
}

rt::derives!(BackgroundCompileTaskTestLazyInnerFunctionsTest, base: BackgroundCompileTaskTest);

impl BackgroundCompileTaskTestLazyInnerFunctionsTest {
    pub unsafe fn test_body(&self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(
                BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_TEST_BODY_RAW_SCRIPT.p().cast(),
                103,
                js_parameter_count(0) as u16,
            ),
        );
        let f = self.run_js_external_one_byte_string_resource(script.cast());
        let shared = handle::<_, Handle_2<SharedFunctionInfo>>(f.shared(), self.isolate());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"shared->is_compiled()",
            231
        );
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_ptr(self.new_background_compile_task(self.isolate(), shared)));
        // There's already a task for this SFI.

        task.run_on_main_thread(self.isolate());
        assert_true!(
            Compiler::finalize_background_compile_task(task.get(), self.isolate(), ClearExceptionFlag::KEEP_EXCEPTION),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)",
            239
        );
        assert_true!(
            shared.is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"shared->is_compiled()",
            240
        );
        let e = <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(c"f();".p()));
        assert_false_2!(
            e.shared().is_compiled(),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"e->shared()->is_compiled()",
            244
        );
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_lazy_inner_functions_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackgroundCompileTaskTest".p(), rt::zeroed!(allocator<i8>))).0), c"LazyInnerFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 217)).0), get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 217), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".p(), 217), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackgroundCompileTaskTestLazyInnerFunctionsTest>(TestFactoryImpl::<BackgroundCompileTaskTestLazyInnerFunctionsTest>::new_background_compile_task_test_lazy_inner_functions_test())).0).release().cast())
    };
}

pub static BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_TEST_BODY_RAW_SCRIPT: rt::Const<[i8; 104]> = rt::Const::new(rt::chars(b"function g() {\n  f = function() {\n    function e() { return 42; };\n    return e;\n  }\n  return f;\n}\ng();"));

impl BackgroundCompileTaskTestLazyInnerFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackgroundCompileTaskTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackgroundCompileTaskTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestLazyInnerFunctionsTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestLazyInnerFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundCompileTaskTestLazyInnerFunctionsTestVtable {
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
