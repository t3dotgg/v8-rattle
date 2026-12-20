// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/minimal-stack-unittest.cc

use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{NewStringType, Number, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::memory::{UniquePtrMinimalStackTestMinimalStackInTurbofanAllocateTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorFixedArrayHandleAllocator;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals;
use crate::test_::unittests::heap::heap_utils::WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin;
use crate::test_::unittests::test_utils::{
    CrashKeyStore, WithIsolateMixinTestWithPlatformWithCppHeap, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_floating_point_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackTestMinimalStackInTurbofanAllocateTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl MinimalStackTestMinimalStackInTurbofanAllocateTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(crash_key_store = CrashKeyStore::construct());
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        )));
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy_feedback_allocation, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).enable_lazy_source_positions, true);
        let context = Context::make(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Set up the run() method and ensure it is compiled by Turbofan.
        let script_src_part1: *const i8 = c"function run(x) {\n  return x + 1.1;\n}\n%PrepareFunctionForOptimization(run);\nrun(1);\nrun(2);\n%OptimizeFunctionOnNextCall(run);\nrun(3);\n".as_ptr();
        // This code should have only one allocation: the HeapNumber returned from `x
        // + 1.1`.
        let script_src_part2: *const i8 = c"run(4);\n".as_ptr();
        let source_part1 = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            script_src_part1,
            NewStringType::Normal,
            -1,
        ));
        rt::local!(
            origin_part1 = ScriptOrigin::construct(
                Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                    ),
                    c"test_part1.js".as_ptr(),
                    NewStringType::Normal,
                    -1
                ))),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let script_part1 =
            MaybeLocal::<Script>::to_local_checked(&mut Script::compile(context, source_part1, origin_part1));
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script_part1),
            context,
        ));
        let source_part2 = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            script_src_part2,
            NewStringType::Normal,
            -1,
        ));
        rt::local!(
            origin_part2 = ScriptOrigin::construct(
                Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                    ),
                    c"test_part2.js".as_ptr(),
                    NewStringType::Normal,
                    -1
                ))),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let script_part2 =
            MaybeLocal::<Script>::to_local_checked(&mut Script::compile(context, source_part2, origin_part2));
        // Disable inline allocation so that allocating the HeapNumber triggers the
        // slow path.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).inline_new, false);
        Heap::disable_inline_allocation(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        )));
        // Register a GC epilogue callback to trigger Isolate::build_minimal_stack().
        let gc_epilogue_callback = MinimalStackTestMinimalStackInTurbofanAllocateTestTestBodyClosure { _empty: 0 };
        let local_heap = Heap::main_thread_local_heap(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        )));
        LocalHeap::add_gc_epilogue_callback(
            local_heap,
            MinimalStackTestMinimalStackInTurbofanAllocateTestTestBodyClosure::to_fn(&raw const gc_epilogue_callback),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ) as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
        // Force a GC on the HeapNumber allocation to trigger the GC epilogue
        // callback.
        Heap::set_force_gc_on_next_allocation(
            Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )),
            true,
        );
        if !Heap::new_space(Isolate::heap(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
        ))
        .is_null()
        {
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_full_space_new_space(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin, Heap::new_space(Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>))), std::ptr::null_mut::<VectorFixedArrayHandleAllocator>());
        } else {
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_full_space(Heap::old_space(Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>))) as *mut PagedSpace);
        }
        let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script_part2),
            context,
        ));
        LocalHeap::remove_gc_epilogue_callback(
            local_heap,
            MinimalStackTestMinimalStackInTurbofanAllocateTestTestBodyClosure::to_fn(&raw const gc_epilogue_callback),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ) as *mut rt::c_void,
        );
        // Just for sanity.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_number(Local::<Value>::arrow(
                        &raw const result
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"5.1".as_ptr(),
                c"result.As<v8::Number>()->Value()".as_ptr(),
                5.1,
                Number::value(Local::<Number>::arrow(&result.as_number())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Assert that the run() method is reported on the stack trace.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CrashKeyStore::has_key(crash_key_store, t.live())),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.HasKey(\"v8-oom-stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut output = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>));
            CrashKeyStore::value_for_key(&raw mut output, crash_key_store, t.live());
        }
        let _output = rt::guard(&raw mut output);
        let expected_output: *const i8 = c"run in test_part1.js\n<none> in test_part2.js\n$\n".as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, *const i8>(
                &raw mut gtest_ar,
                c"output".as_ptr(),
                c"expected_output".as_ptr(),
                &raw const output,
                &raw const expected_output,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMinimalStackTestMinimalStackInTurbofanAllocateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MinimalStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"MinimalStackInTurbofanAllocate".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 17);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(), 17), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(), 17), UniquePtrMinimalStackTestMinimalStackInTurbofanAllocateTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<MinimalStackTestMinimalStackInTurbofanAllocateTest>>(TestFactoryImplVtable::<MinimalStackTestMinimalStackInTurbofanAllocateTest>::new_minimal_stack_test_minimal_stack_in_turbofan_allocate_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackTestMinimalStackInTurbofanAllocateTestTestBodyClosure {
    pub _empty: u8,
}

impl MinimalStackTestMinimalStackInTurbofanAllocateTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), data); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void) {
        let isolate = data as *mut Isolate;
        Heap::set_force_gc_on_next_allocation(Isolate::heap(isolate), false);
        Isolate::report_stack_as_crash_key(isolate);
    }
}

impl MinimalStackTestMinimalStackInTurbofanAllocateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const MINIMAL_STACK_TEST_MINIMAL_STACK_IN_TURBOFAN_ALLOCATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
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
    type_info: std::ptr::null(),
    slots: MinimalStackTestMinimalStackInTurbofanAllocateTestVtable {
        destroy: MinimalStackTestMinimalStackInTurbofanAllocateTest::destroy,
        delete: |p0| unsafe {
            MinimalStackTestMinimalStackInTurbofanAllocateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinimalStackTestMinimalStackInTurbofanAllocateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
