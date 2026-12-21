// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/minimal-stack-unittest.cc

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::memory::{UniquePtrMinimalStackTestMinimalStackInTurbofanAllocateTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals;
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, CrashKeyStore, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_double_eq, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::FormatForComparisonStr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackTestMinimalStackInTurbofanAllocateTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(MinimalStackTestMinimalStackInTurbofanAllocateTest, base: TestWithHeapInternals);

impl MinimalStackTestMinimalStackInTurbofanAllocateTest {
    pub unsafe fn test_body(&self) {
        rt::object!(crash_key_store = CrashKeyStore::construct());
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        V8_FLAGS.allow_natives_syntax.set(true);
        V8_FLAGS.lazy_feedback_allocation.set(false);
        V8_FLAGS.stress_concurrent_allocation.set(false);
        V8_FLAGS.enable_lazy_source_positions.set(true);
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Set up the run() method and ensure it is compiled by Turbofan.
        let script_src_part1 = c"function run(x) {\n  return x + 1.1;\n}\n%PrepareFunctionForOptimization(run);\nrun(1);\nrun(2);\n%OptimizeFunctionOnNextCall(run);\nrun(3);\n".p();
        // This code should have only one allocation: the HeapNumber returned from `x
        // + 1.1`.
        let script_src_part2 = c"run(4);\n".p();
        let source_part1 = Ptr::to(&mut String::new_from_utf8(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            script_src_part1,
            NewStringType::Normal,
            -1,
        ))
        .to_local_checked();
        rt::local!(origin_part1 = ScriptOrigin::construct(Local::from_local(Ptr::to(&mut String::new_from_utf8(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"test_part1.js".p(), NewStringType::Normal, -1)).to_local_checked()), 0, 0, false, -1, Local::new(), false, false, false, Local::new()));
        let script_part1 = Ptr::to(&mut Script::compile(context, source_part1, origin_part1)).to_local_checked();
        Ptr::to(&mut script_part1.run(context)).to_local_checked();
        let source_part2 = Ptr::to(&mut String::new_from_utf8(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            script_src_part2,
            NewStringType::Normal,
            -1,
        ))
        .to_local_checked();
        rt::local!(origin_part2 = ScriptOrigin::construct(Local::from_local(Ptr::to(&mut String::new_from_utf8(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"test_part2.js".p(), NewStringType::Normal, -1)).to_local_checked()), 0, 0, false, -1, Local::new(), false, false, false, Local::new()));
        let script_part2 = Ptr::to(&mut Script::compile(context, source_part2, origin_part2)).to_local_checked();
        // Disable inline allocation so that allocating the HeapNumber triggers the
        // slow path.
        V8_FLAGS.inline_new.set(false);
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().disable_inline_allocation();
        // Register a GC epilogue callback to trigger Isolate::build_minimal_stack().
        let gc_epilogue_callback = MinimalStackTestMinimalStackInTurbofanAllocateTestTestBodyClosure { _empty: 0 };
        let local_heap = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .heap_mut()
        .main_thread_local_heap();
        local_heap.add_gc_epilogue_callback(gc_epilogue_callback.to_fn(), WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).cast(), GCCallbacksInSafepoint::ALL);
        // Force a GC on the HeapNumber allocation to trigger the GC epilogue
        // callback.
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().set_force_gc_on_next_allocation(true);
        if !WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().new_space().is_null() {
            self.simulate_full_space_new_space(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().new_space(), Ptr::null());
        } else {
            TestWithHeapInternals::simulate_full_space(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().old_space().cast());
        }
        let result = Ptr::to(&mut script_part2.run(context)).to_local_checked();
        local_heap.remove_gc_epilogue_callback(gc_epilogue_callback.to_fn(), WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).cast());
        // Just for sanity.
        assert_true!(
            result.is_number(),
            c"../../test/unittests/heap/minimal-stack-unittest.cc",
            c"result->IsNumber()",
            87
        );
        expect_double_eq!(
            5.1,
            result.as_number().value(),
            c"5.1",
            c"result.As<v8::Number>()->Value()",
            c"../../test/unittests/heap/minimal-stack-unittest.cc",
            88
        );
        // Assert that the run() method is reported on the stack trace.
        expect_true!(
            crash_key_store.has_key(Ptr::to(
                &mut rt::scoped(string::with_value(c"v8-oom-stack".p(), rt::zeroed!(allocator<i8>))).0
            )),
            c"../../test/unittests/heap/minimal-stack-unittest.cc",
            c"crash_key_store.HasKey(\"v8-oom-stack\")",
            91
        );
        rt::object!(string, mut output = crash_key_store.value_for_key(Ptr::to(&mut rt::scoped(string::with_value(c"v8-oom-stack".p(), rt::zeroed!(allocator<i8>))).0)));
        let expected_output = c"run in test_part1.js\n<none> in test_part2.js\n$\n".p();
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, Ptr<i8>, FormatForComparisonStr>(c"output".p(), c"expected_output".p(), output.p(), expected_output.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/minimal-stack-unittest.cc".p(),
                    97,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MinimalStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"MinimalStackInTurbofanAllocate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/minimal-stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 17)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/minimal-stack-unittest.cc".p(), 17), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/minimal-stack-unittest.cc".p(), 17), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMinimalStackTestMinimalStackInTurbofanAllocateTest>(TestFactoryImpl::<MinimalStackTestMinimalStackInTurbofanAllocateTest>::new_minimal_stack_test_minimal_stack_in_turbofan_allocate_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackTestMinimalStackInTurbofanAllocateTestTestBodyClosure {
    pub _empty: u8,
}

impl MinimalStackTestMinimalStackInTurbofanAllocateTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: Ptr<rt::c_void>) { rt::zeroed!(Self).call(data); }

    pub unsafe fn __invoke_plain(p0: *mut rt::c_void) { Self::__invoke(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, data: Ptr<rt::c_void>) {
        let isolate = data.cast::<Isolate>();
        isolate.heap_mut().set_force_gc_on_next_allocation(false);
        isolate.report_stack_as_crash_key();
    }
}

impl MinimalStackTestMinimalStackInTurbofanAllocateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINIMAL_STACK_TEST_MINIMAL_STACK_IN_TURBOFAN_ALLOCATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackTestMinimalStackInTurbofanAllocateTestVtable {
    pub destroy: unsafe fn(*mut MinimalStackTestMinimalStackInTurbofanAllocateTest),
    pub delete: unsafe fn(*mut MinimalStackTestMinimalStackInTurbofanAllocateTest),
    pub set_up: unsafe fn(*mut MinimalStackTestMinimalStackInTurbofanAllocateTest),
    pub tear_down: unsafe fn(*mut MinimalStackTestMinimalStackInTurbofanAllocateTest),
    pub test_body: unsafe fn(*mut MinimalStackTestMinimalStackInTurbofanAllocateTest),
    pub setup: unsafe fn(*mut MinimalStackTestMinimalStackInTurbofanAllocateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINIMAL_STACK_TEST_MINIMAL_STACK_IN_TURBOFAN_ALLOCATE_TEST_VTABLE: rt::Const<(
    rt::VTable<MinimalStackTestMinimalStackInTurbofanAllocateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinimalStackTestMinimalStackInTurbofanAllocateTestVtable {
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
