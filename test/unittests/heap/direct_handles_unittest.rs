// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/direct-handles-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_internal::{NULL_ADDRESS, WrappedIterator, WrappedIteratorHeapNumber, WrappedIteratorString};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{NewStringType, Number, String};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    ConstructWithIsolateAndCapacity, Delete, UniquePtrDirectHandleVectorTestUninitializedMajorGCTest,
    UniquePtrDirectHandleVectorTestUninitializedMinorGCTest,
    UniquePtrDirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest,
    UniquePtrDirectHandlesContainerTestSmallVectorBigTest,
    UniquePtrDirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest,
    UniquePtrDirectHandlesContainerTestSmallVectorSmallTest,
    UniquePtrDirectHandlesContainerTestVectorInBackgroundThreadTest, UniquePtrDirectHandlesContainerTestVectorTest,
    UniquePtrDirectHandlesTestCreateDirectHandleFromLocalTest,
    UniquePtrDirectHandlesTestCreateLocalFromDirectHandleTest, UniquePtrDirectHandlesTestCreateMaybeDirectHandleTest,
    UniquePtrDirectHandlesTestCreateMaybeDirectObjectHandleTest, UniquePtrDirectHandlesTestHandleNullTest,
    UniquePtrDirectHandlesTestIsIdenticalToTest, UniquePtrDirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest,
    UniquePtrHeapNumberDirectHandleSmallVector, UniquePtrHeapNumberDirectHandleVector, allocator, make_unique,
    make_unique_isolate_container_background_thread,
};
use crate::lib::ostream::ostream;
use crate::lib::sstream::ostringstream;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, ThreadKind};
use crate::src::copies::base::small_vector::INLINE_SIZE_10;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmallVector, DirectHandleUnchecked, DirectHandleVector, Handle,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, MaybeObjectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::objects::string;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_u32_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateDirectHandleFromLocalTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesTestCreateDirectHandleFromLocalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let foo = String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            rt::literal(b"foo\0"),
            NewStringType::Normal,
        );
        let direct = Utils::open_direct_handle_string(Local::<String>::deref(&raw const foo));
        let handle = Utils::open_indirect_handle_string(Local::<String>::deref(&raw const foo));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<string::String>, Tagged<string::String>>(
                &raw mut gtest_ar,
                c"*direct".as_ptr(),
                c"*handle".as_ptr(),
                &direct.deref(),
                &handle.deref(),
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        26,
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
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CreateDirectHandleFromLocal".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 19)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 19), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 19), UniquePtrDirectHandlesTestCreateDirectHandleFromLocalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandlesTestCreateDirectHandleFromLocalTest>, UniquePtrDirectHandlesTestCreateDirectHandleFromLocalTest>(TestFactoryImpl::<DirectHandlesTestCreateDirectHandleFromLocalTest>::new_direct_handles_test_create_direct_handle_from_local_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTestCreateDirectHandleFromLocalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLES_TEST_CREATE_DIRECT_HANDLE_FROM_LOCAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateDirectHandleFromLocalTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub delete: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub setup: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_CREATE_DIRECT_HANDLE_FROM_LOCAL_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestCreateDirectHandleFromLocalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTestCreateDirectHandleFromLocalTestVtable {
        destroy: DirectHandlesTestCreateDirectHandleFromLocalTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesTestCreateDirectHandleFromLocalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesTestCreateDirectHandleFromLocalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestHandleNullTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesTestHandleNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let n = DirectHandle::<Object>::with_object_object(
            TaggedObject::with_o(NULL_ADDRESS),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(n.is_null()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        33,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n.is_null()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static DIRECT_HANDLES_TEST_HANDLE_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_handle_null_test_test_info() {
    *DIRECT_HANDLES_TEST_HANDLE_NULL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(crate::lib::string::string::with_s(
                c"DirectHandlesTest".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
            c"HandleNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(crate::lib::string::string::with_s(
                    c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                29,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                29,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                29,
            ),
            UniquePtrDirectHandlesTestHandleNullTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DirectHandlesTestHandleNullTest>,
                    UniquePtrDirectHandlesTestHandleNullTest,
                >(
                    TestFactoryImpl::<DirectHandlesTestHandleNullTest>::new_direct_handles_test_handle_null_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DirectHandlesTestHandleNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLES_TEST_HANDLE_NULL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestHandleNullTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub delete: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub setup: unsafe fn(*mut DirectHandlesTestHandleNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_HANDLE_NULL_TEST_VTABLE: rt::Const<
    (rt::VTable<DirectHandlesTestHandleNullTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTestHandleNullTestVtable {
        destroy: DirectHandlesTestHandleNullTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesTestHandleNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesTestHandleNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateLocalFromDirectHandleTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesTestCreateLocalFromDirectHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let handle = FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        );
        let direct = DirectHandle::<string::String>::from_handle(handle);
        let l1 = Utils::to_local_string(direct);
        let l2 = Utils::to_local::<string::String, String>(handle);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Local<String>, Local<String>>(
                &raw mut gtest_ar,
                c"l1".as_ptr(),
                c"l2".as_ptr(),
                &raw const l1,
                &raw const l2,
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIRECT_HANDLES_TEST_CREATE_LOCAL_FROM_DIRECT_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_create_local_from_direct_handle_test_test_info() {
    *DIRECT_HANDLES_TEST_CREATE_LOCAL_FROM_DIRECT_HANDLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CreateLocalFromDirectHandle".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 36)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 36), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 36), UniquePtrDirectHandlesTestCreateLocalFromDirectHandleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandlesTestCreateLocalFromDirectHandleTest>, UniquePtrDirectHandlesTestCreateLocalFromDirectHandleTest>(TestFactoryImpl::<DirectHandlesTestCreateLocalFromDirectHandleTest>::new_direct_handles_test_create_local_from_direct_handle_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTestCreateLocalFromDirectHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLES_TEST_CREATE_LOCAL_FROM_DIRECT_HANDLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateLocalFromDirectHandleTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub delete: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub setup: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_CREATE_LOCAL_FROM_DIRECT_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestCreateLocalFromDirectHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTestCreateLocalFromDirectHandleTestVtable {
        destroy: DirectHandlesTestCreateLocalFromDirectHandleTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesTestCreateLocalFromDirectHandleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesTestCreateLocalFromDirectHandleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateMaybeDirectHandleTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesTestCreateMaybeDirectHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let handle = FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        );
        let direct = DirectHandle::<string::String>::from_handle(handle);
        let maybe_direct = MaybeDirectHandle::<string::String>::from_direct_handle(direct);
        let maybe_handle = MaybeHandle::<string::String>::from_handle::<string::String>(handle);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<string::String>, Tagged<string::String>>(
                &raw mut gtest_ar,
                c"*maybe_direct.ToHandleChecked()".as_ptr(),
                c"*maybe_handle.ToHandleChecked()".as_ptr(),
                &maybe_direct.to_handle_checked().deref(),
                &maybe_handle.to_handle_checked().deref(),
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_create_maybe_direct_handle_test_test_info() {
    *DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_HANDLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CreateMaybeDirectHandle".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 48)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 48), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 48), UniquePtrDirectHandlesTestCreateMaybeDirectHandleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandlesTestCreateMaybeDirectHandleTest>, UniquePtrDirectHandlesTestCreateMaybeDirectHandleTest>(TestFactoryImpl::<DirectHandlesTestCreateMaybeDirectHandleTest>::new_direct_handles_test_create_maybe_direct_handle_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTestCreateMaybeDirectHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_HANDLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateMaybeDirectHandleTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub delete: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub setup: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestCreateMaybeDirectHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTestCreateMaybeDirectHandleTestVtable {
        destroy: DirectHandlesTestCreateMaybeDirectHandleTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesTestCreateMaybeDirectHandleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesTestCreateMaybeDirectHandleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateMaybeDirectObjectHandleTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesTestCreateMaybeDirectObjectHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let handle = FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        );
        let direct = DirectHandle::<string::String>::from_handle(handle);
        let maybe_direct = MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle(direct));
        let maybe_handle = MaybeObjectHandle::with_object(Handle::<Object>::from_handle::<string::String>(handle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(
                &raw mut gtest_ar,
                c"*maybe_direct".as_ptr(),
                c"*maybe_handle".as_ptr(),
                &maybe_direct.deref(),
                &maybe_handle.deref(),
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_OBJECT_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_create_maybe_direct_object_handle_test_test_info() {
    *DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_OBJECT_HANDLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CreateMaybeDirectObjectHandle".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 60)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 60), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 60), UniquePtrDirectHandlesTestCreateMaybeDirectObjectHandleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandlesTestCreateMaybeDirectObjectHandleTest>, UniquePtrDirectHandlesTestCreateMaybeDirectObjectHandleTest>(TestFactoryImpl::<DirectHandlesTestCreateMaybeDirectObjectHandleTest>::new_direct_handles_test_create_maybe_direct_object_handle_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTestCreateMaybeDirectObjectHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_OBJECT_HANDLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateMaybeDirectObjectHandleTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub delete: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub setup: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_OBJECT_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestCreateMaybeDirectObjectHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTestCreateMaybeDirectObjectHandleTestVtable {
        destroy: DirectHandlesTestCreateMaybeDirectObjectHandleTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesTestCreateMaybeDirectObjectHandleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesTestCreateMaybeDirectObjectHandleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestIsIdenticalToTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesTestIsIdenticalToTest {
    pub unsafe fn test_body(this: *mut Self) {
        let d1 = DirectHandle::<string::String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        let d2 = d1;
        let d3 = DirectHandle::<string::String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
            c"bar".as_ptr(),
            AllocationType::Young,
        ));
        let d4 = DirectHandle::<string::String>::new();
        let d5 = DirectHandle::<string::String>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        d1.is_identical_to_direct_handle::<string::String>(d2)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        82,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d2)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        d2.is_identical_to_direct_handle::<string::String>(d1)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        83,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d2.is_identical_to(d1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        d1.is_identical_to_direct_handle::<string::String>(d3)
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        84,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d3)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        d1.is_identical_to_direct_handle::<string::String>(d4)
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        85,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d4)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        d4.is_identical_to_direct_handle::<string::String>(d1)
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        86,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d4.is_identical_to(d1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        d4.is_identical_to_direct_handle::<string::String>(d5)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        87,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d4.is_identical_to(d5)".as_ptr(),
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
    }
}

pub static DIRECT_HANDLES_TEST_IS_IDENTICAL_TO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_is_identical_to_test_test_info() {
    *DIRECT_HANDLES_TEST_IS_IDENTICAL_TO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(crate::lib::string::string::with_s(
                c"DirectHandlesTest".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
            c"IsIdenticalTo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(crate::lib::string::string::with_s(
                    c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                72,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrDirectHandlesTestIsIdenticalToTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DirectHandlesTestIsIdenticalToTest>,
                    UniquePtrDirectHandlesTestIsIdenticalToTest,
                >(
                    TestFactoryImpl::<DirectHandlesTestIsIdenticalToTest>::new_direct_handles_test_is_identical_to_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DirectHandlesTestIsIdenticalToTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLES_TEST_IS_IDENTICAL_TO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestIsIdenticalToTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub delete: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub setup: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_IS_IDENTICAL_TO_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestIsIdenticalToTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTestIsIdenticalToTestVtable {
        destroy: DirectHandlesTestIsIdenticalToTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesTestIsIdenticalToTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesTestIsIdenticalToTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest {
    pub unsafe fn test_body(this: *mut Self) {
        let foo = DirectHandle::<string::String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        let bar = DirectHandle::<string::String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
            c"bar".as_ptr(),
            AllocationType::Young,
        ));
        let d1 = MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle(foo));
        let d2 = MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle(foo));
        let d3 = MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle(bar));
        let d4 = MaybeObjectDirectHandle::new();
        let d5 = MaybeObjectDirectHandle::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(d1.is_identical_to(&raw const d2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        102,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d2)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(d2.is_identical_to(&raw const d1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        103,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d2.is_identical_to(d1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(d1.is_identical_to(&raw const d3)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        104,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d3)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(d1.is_identical_to(&raw const d4)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        105,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d4)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(d4.is_identical_to(&raw const d1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        106,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d4.is_identical_to(d1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(d4.is_identical_to(&raw const d5)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        107,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d4.is_identical_to(d5)".as_ptr(),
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
    }
}

pub static DIRECT_HANDLES_TEST_MAYBE_OBJECT_DIRECT_HANDLE_IS_IDENTICAL_TO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_maybe_object_direct_handle_is_identical_to_test_test_info() {
    *DIRECT_HANDLES_TEST_MAYBE_OBJECT_DIRECT_HANDLE_IS_IDENTICAL_TO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MaybeObjectDirectHandleIsIdenticalTo".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 90)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 90), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 90), UniquePtrDirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest>, UniquePtrDirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest>(TestFactoryImpl::<DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest>::new_direct_handles_test_maybe_object_direct_handle_is_identical_to_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(DIRECT_HANDLES_TEST_MAYBE_OBJECT_DIRECT_HANDLE_IS_IDENTICAL_TO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub delete: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub setup:
        unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_MAYBE_OBJECT_DIRECT_HANDLE_IS_IDENTICAL_TO_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTestVtable {
        destroy: DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_container_of_direct_handles_direct_handle_small_vector(
    isolate: *mut Isolate,
    container: *mut DirectHandleSmallVector<string::String, 10>,
    capacity: i32,
) {
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let context = Context::make(
        v8_isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(scope = ContextScope::construct(context));
    for i in 0..capacity {
        rt::object!(os = ostringstream::construct());
        ostream::shl_i32(os as *mut ostream, i);
        {
            rt::temp!(t, crate::lib::string::string);
            DirectHandleSmallVector::<string::String, 10>::push_back(
                container,
                DirectHandle::<string::String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    crate::lib::string::string::c_str({
                        ostringstream::str(t.p(), os);
                        t.live()
                    }),
                    AllocationType::Young,
                )),
            );
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"static_cast<size_t>(capacity)".as_ptr(),
            c"container.size()".as_ptr(),
            &(capacity as usize),
            &DirectHandleSmallVector::<string::String, 10>::size(container),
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
                    c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                    327,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut begin = DirectHandleSmallVector::<string::String, 10>::begin(container);
    let end = DirectHandleSmallVector::<string::String, 10>::end(container);
    while !begin.eq(&raw const end) {
        let string = *begin.deref();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(string.is_null()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        330,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string.is_null()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        WrappedIterator::<*mut DirectHandleUnchecked<string::String>, DirectHandle<string::String>>::inc(
            &raw mut begin,
        );
    }
    let mut i: i32 = 0;
    while i < capacity {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_u32_2(
                &raw mut gtest_ar,
                c"container[i]->length()".as_ptr(),
                c"0u".as_ptr(),
                &string::String::length(
                    (*DirectHandleSmallVector::<string::String, 10>::index_mut(container, i as usize))
                        .arrow()
                        .arrow()
                        .arrow(),
                ),
                &0,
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_u32_2(
                &raw mut gtest_ar,
                c"(*container[i])->length()".as_ptr(),
                c"0u".as_ptr(),
                &string::String::length(
                    (*DirectHandleSmallVector::<string::String, 10>::index_mut(container, i as usize)).deref().arrow(),
                ),
                &0,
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let string =
            Utils::to_local_string(*DirectHandleSmallVector::<string::String, 10>::index_mut(container, i as usize));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"string->ToNumber(context).ToLocalChecked()->Value()".as_ptr(),
                &raw const i,
                &Number::value(Local::<Number>::arrow(&MaybeLocal::<Number>::to_local_checked(&mut Value::to_number(
                    Local::<String>::arrow(&raw const string) as *const Value,
                    context,
                )))),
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn test_container_of_direct_handles_direct_handle_vector(
    isolate: *mut Isolate,
    container: *mut DirectHandleVector<string::String>,
    capacity: i32,
) {
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let context = Context::make(
        v8_isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(scope = ContextScope::construct(context));
    for i in 0..capacity {
        rt::object!(os = ostringstream::construct());
        ostream::shl_i32(os as *mut ostream, i);
        {
            rt::temp!(t, crate::lib::string::string);
            DirectHandleVector::<string::String>::push_back(
                container,
                DirectHandle::<string::String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    crate::lib::string::string::c_str({
                        ostringstream::str(t.p(), os);
                        t.live()
                    }),
                    AllocationType::Young,
                )),
            );
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"static_cast<size_t>(capacity)".as_ptr(),
            c"container.size()".as_ptr(),
            &(capacity as usize),
            &DirectHandleVector::<string::String>::size(container),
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
                    c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                    327,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut begin = DirectHandleVector::<string::String>::begin(container);
    let end = DirectHandleVector::<string::String>::end(container);
    while !WrappedIteratorString::eq(&raw const begin, &raw const end) {
        let string = *begin.deref();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(string.is_null()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, crate::lib::string::string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                        330,
                        crate::lib::string::string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string.is_null()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        WrappedIteratorString::inc(&raw mut begin);
    }
    let mut i: i32 = 0;
    while i < capacity {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_u32_2(
                &raw mut gtest_ar,
                c"container[i]->length()".as_ptr(),
                c"0u".as_ptr(),
                &string::String::length(
                    (*DirectHandleVector::<string::String>::index_mut(container, i as usize)).arrow().arrow().arrow(),
                ),
                &0,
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_u32_2(
                &raw mut gtest_ar,
                c"(*container[i])->length()".as_ptr(),
                c"0u".as_ptr(),
                &string::String::length(
                    (*DirectHandleVector::<string::String>::index_mut(container, i as usize)).deref().arrow(),
                ),
                &0,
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let string = Utils::to_local_string(*DirectHandleVector::<string::String>::index_mut(container, i as usize));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"string->ToNumber(context).ToLocalChecked()->Value()".as_ptr(),
                &raw const i,
                &Number::value(Local::<Number>::arrow(&MaybeLocal::<Number>::to_local_checked(&mut Value::to_number(
                    Local::<String>::arrow(&raw const string) as *const Value,
                    context,
                )))),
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerBackgroundThread<Container> {
    pub base: ParkingThread,
    pub isolate: *mut Isolate,
    pub capacity: i32,
    pub _of: std::marker::PhantomData<Container>,
}

impl<Container: Copy> ContainerBackgroundThread<Container> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ContainerBackgroundThreadVtable<Container>)).delete)(this)
    }
}

impl ContainerBackgroundThread<DirectHandleSmallVector<HeapNumber, 10>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"ContainerBackgroundThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(CONTAINER_BACKGROUND_THREAD_DIRECT_HANDLE_SMALL_VECTOR_VTABLE);
        (*this).isolate = isolate;
        (*this).capacity = capacity;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        {
            rt::object!(
                isolate = LocalIsolate::construct(
                    (*this).isolate,
                    ThreadKind::Background,
                    Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
                )
            );
            let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
            rt::object!(handle_scope = LocalHandleScope::construct(isolate));
            rt::object!(DirectHandleSmallVector<HeapNumber, 10>, container = DirectHandleSmallVector::<HeapNumber, 10>::construct::<LocalIsolate, { INLINE_SIZE_10 }>(isolate));
            let mut i: i32 = 0;
            while i < (*this).capacity {
                DirectHandleSmallVector::<HeapNumber, 10>::push_back(
                    container,
                    DirectHandle::<HeapNumber>::from_handle(FactoryBase::<LocalFactory>::new_heap_number_old(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        i as f64,
                    )),
                );
                i += 1;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(capacity_)".as_ptr(),
                    c"container.size()".as_ptr(),
                    &((*this).capacity as usize),
                    &DirectHandleSmallVector::<HeapNumber, 10>::size(container),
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
                            c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            366,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let mut begin = DirectHandleSmallVector::<HeapNumber, 10>::begin(container);
            let end = DirectHandleSmallVector::<HeapNumber, 10>::end(container);
            while !begin.eq(&raw const end) {
                let number = begin.deref() as *const DirectHandle<HeapNumber>;
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool((*number).is_null()),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, crate::lib::string::string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                                369,
                                crate::lib::string::string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"number.is_null()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                WrappedIterator::<*mut DirectHandleUnchecked<HeapNumber>, DirectHandle<HeapNumber>>::inc(
                    &raw mut begin,
                );
            }
            let mut i: i32 = 0;
            while i < (*this).capacity {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, f64>(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"container[i]->value()".as_ptr(),
                        &raw const i,
                        &HeapNumber::value(
                            (*DirectHandleSmallVector::<HeapNumber, 10>::index_mut(container, i as usize))
                                .arrow()
                                .arrow()
                                .arrow(),
                        ),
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
                                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                372,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, f64>(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"(*container[i])->value()".as_ptr(),
                        &raw const i,
                        &HeapNumber::value(
                            (*DirectHandleSmallVector::<HeapNumber, 10>::index_mut(container, i as usize))
                                .deref()
                                .arrow(),
                        ),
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
                                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                373,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

impl ContainerBackgroundThread<DirectHandleVector<HeapNumber>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"ContainerBackgroundThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(CONTAINER_BACKGROUND_THREAD_DIRECT_HANDLE_VECTOR_VTABLE);
        (*this).isolate = isolate;
        (*this).capacity = capacity;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        {
            rt::object!(
                isolate = LocalIsolate::construct(
                    (*this).isolate,
                    ThreadKind::Background,
                    Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
                )
            );
            let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
            rt::object!(handle_scope = LocalHandleScope::construct(isolate));
            rt::scoped!(
                DirectHandleVector<HeapNumber>,
                container = DirectHandleVector::<HeapNumber>::from_local_isolate(isolate)
            );
            let mut i: i32 = 0;
            while i < (*this).capacity {
                DirectHandleVector::<HeapNumber>::push_back(
                    &raw mut container,
                    DirectHandle::<HeapNumber>::from_handle(FactoryBase::<LocalFactory>::new_heap_number_old(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        i as f64,
                    )),
                );
                i += 1;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(capacity_)".as_ptr(),
                    c"container.size()".as_ptr(),
                    &((*this).capacity as usize),
                    &DirectHandleVector::<HeapNumber>::size(&raw const container),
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
                            c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            366,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let mut begin = DirectHandleVector::<HeapNumber>::begin(&raw mut container);
            let end = DirectHandleVector::<HeapNumber>::end(&raw mut container);
            while !WrappedIteratorHeapNumber::eq(&raw const begin, &raw const end) {
                let number = begin.deref() as *const DirectHandle<HeapNumber>;
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool((*number).is_null()),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, crate::lib::string::string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/heap/direct-handles-unittest.cc"),
                                369,
                                crate::lib::string::string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"number.is_null()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                WrappedIteratorHeapNumber::inc(&raw mut begin);
            }
            let mut i: i32 = 0;
            while i < (*this).capacity {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, f64>(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"container[i]->value()".as_ptr(),
                        &raw const i,
                        &HeapNumber::value(
                            (*DirectHandleVector::<HeapNumber>::index_mut(&raw mut container, i as usize))
                                .arrow()
                                .arrow()
                                .arrow(),
                        ),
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
                                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                372,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, f64>(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"(*container[i])->value()".as_ptr(),
                        &raw const i,
                        &HeapNumber::value(
                            (*DirectHandleVector::<HeapNumber>::index_mut(&raw mut container, i as usize))
                                .deref()
                                .arrow(),
                        ),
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
                                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                373,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

impl<Container: Copy> Delete<(), (), ()> for ContainerBackgroundThread<Container> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { ContainerBackgroundThread::<Container>::delete(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerBackgroundThreadVtable<Container> {
    pub destroy: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub delete: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub run: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub notify_started_and_dispatch: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub dispatch: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub _of: std::marker::PhantomData<Container>,
}

pub static CONTAINER_BACKGROUND_THREAD_DIRECT_HANDLE_SMALL_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ContainerBackgroundThreadVtable<DirectHandleSmallVector<HeapNumber, 10>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContainerBackgroundThreadVtable::<DirectHandleSmallVector<HeapNumber, 10>> {
        destroy: ContainerBackgroundThread::<DirectHandleSmallVector<HeapNumber, 10>>::destroy,
        delete: |p0| unsafe {
            ContainerBackgroundThread::<DirectHandleSmallVector<HeapNumber, 10>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ContainerBackgroundThread::<DirectHandleSmallVector<HeapNumber, 10>>::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        _of: std::marker::PhantomData,
    },
},));

pub static CONTAINER_BACKGROUND_THREAD_DIRECT_HANDLE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ContainerBackgroundThreadVtable<DirectHandleVector<HeapNumber>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContainerBackgroundThreadVtable::<DirectHandleVector<HeapNumber>> {
        destroy: ContainerBackgroundThread::<DirectHandleVector<HeapNumber>>::destroy,
        delete: |p0| unsafe {
            ContainerBackgroundThread::<DirectHandleVector<HeapNumber>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ContainerBackgroundThread::<DirectHandleVector<HeapNumber>>::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        _of: std::marker::PhantomData,
    },
},));

rt::forward!(ContainerBackgroundThread<DirectHandleSmallVector<HeapNumber, 10>> as ConstructWithIsolateAndCapacity: construct(this: *mut Self, isolate: *mut Isolate, capacity: i32) = ContainerBackgroundThread::<DirectHandleSmallVector<HeapNumber, 10>>::construct);
rt::forward!(ContainerBackgroundThread<DirectHandleVector<HeapNumber>> as ConstructWithIsolateAndCapacity: construct(this: *mut Self, isolate: *mut Isolate, capacity: i32) = ContainerBackgroundThread::<DirectHandleVector<HeapNumber>>::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestVectorTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesContainerTestVectorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            rt::scoped!(
                DirectHandleVector<string::String>,
                vec = DirectHandleVector::<string::String>::new(TestWithIsolate::i_isolate(
                    this as *const TestWithIsolate
                ))
            );
            test_container_of_direct_handles_direct_handle_vector(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                &raw mut vec,
                42,
            );
        }
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_VECTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_vector_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_VECTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Vector".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 385)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 385), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 385), UniquePtrDirectHandlesContainerTestVectorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandlesContainerTestVectorTest>, UniquePtrDirectHandlesContainerTestVectorTest>(TestFactoryImpl::<DirectHandlesContainerTestVectorTest>::new_direct_handles_container_test_vector_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTestVectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLES_CONTAINER_TEST_VECTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestVectorTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub setup: unsafe fn(*mut DirectHandlesContainerTestVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_VECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestVectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTestVectorTestVtable {
        destroy: DirectHandlesContainerTestVectorTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesContainerTestVectorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesContainerTestVectorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorSmallTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesContainerTestSmallVectorSmallTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            rt::object!(DirectHandleSmallVector<string::String, 10>, vec = DirectHandleSmallVector::<string::String, 10>::construct::<Isolate, { INLINE_SIZE_10 }>(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
            test_container_of_direct_handles_direct_handle_small_vector(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                vec,
                7,
            );
        }
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_small_vector_small_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SmallVectorSmall".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 394)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 394), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 394), UniquePtrDirectHandlesContainerTestSmallVectorSmallTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandlesContainerTestSmallVectorSmallTest>, UniquePtrDirectHandlesContainerTestSmallVectorSmallTest>(TestFactoryImpl::<DirectHandlesContainerTestSmallVectorSmallTest>::new_direct_handles_container_test_small_vector_small_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTestSmallVectorSmallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorSmallTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub setup: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestSmallVectorSmallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTestSmallVectorSmallTestVtable {
        destroy: DirectHandlesContainerTestSmallVectorSmallTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesContainerTestSmallVectorSmallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesContainerTestSmallVectorSmallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorBigTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesContainerTestSmallVectorBigTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            rt::object!(DirectHandleSmallVector<string::String, 10>, vec = DirectHandleSmallVector::<string::String, 10>::construct::<Isolate, { INLINE_SIZE_10 }>(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
            test_container_of_direct_handles_direct_handle_small_vector(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                vec,
                42,
            );
        }
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_small_vector_big_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SmallVectorBig".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 403)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 403), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 403), UniquePtrDirectHandlesContainerTestSmallVectorBigTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandlesContainerTestSmallVectorBigTest>, UniquePtrDirectHandlesContainerTestSmallVectorBigTest>(TestFactoryImpl::<DirectHandlesContainerTestSmallVectorBigTest>::new_direct_handles_container_test_small_vector_big_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTestSmallVectorBigTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorBigTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub setup: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestSmallVectorBigTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTestSmallVectorBigTestVtable {
        destroy: DirectHandlesContainerTestSmallVectorBigTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesContainerTestSmallVectorBigTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesContainerTestSmallVectorBigTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestVectorInBackgroundThreadTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesContainerTestVectorInBackgroundThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrHeapNumberDirectHandleVector,
            thread = make_unique_isolate_container_background_thread::<DirectHandleVector<HeapNumber>>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                42
            )
        );
        check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
        ParkingThread::parked_join_local_isolate(
            thread.arrow() as *mut ParkingThread,
            Isolate::main_thread_local_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
        );
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_VECTOR_IN_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_vector_in_background_thread_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_VECTOR_IN_BACKGROUND_THREAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(crate::lib::string::string::with_s(
                c"DirectHandlesContainerTest".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
            c"VectorInBackgroundThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(crate::lib::string::string::with_s(
                    c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                412,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                412,
            ),
            UniquePtrDirectHandlesContainerTestVectorInBackgroundThreadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DirectHandlesContainerTestVectorInBackgroundThreadTest>,
                    UniquePtrDirectHandlesContainerTestVectorInBackgroundThreadTest,
                >(TestFactoryImpl::<
                    DirectHandlesContainerTestVectorInBackgroundThreadTest,
                >::new_direct_handles_container_test_vector_in_background_thread_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DirectHandlesContainerTestVectorInBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(DIRECT_HANDLES_CONTAINER_TEST_VECTOR_IN_BACKGROUND_THREAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestVectorInBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub setup:
        unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_VECTOR_IN_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestVectorInBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTestVectorInBackgroundThreadTestVtable {
        destroy: DirectHandlesContainerTestVectorInBackgroundThreadTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesContainerTestVectorInBackgroundThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesContainerTestVectorInBackgroundThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrHeapNumberDirectHandleSmallVector,
            thread = make_unique_isolate_container_background_thread::<DirectHandleSmallVector<HeapNumber, 10>>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                7
            )
        );
        check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
        ParkingThread::parked_join_local_isolate(
            thread.arrow() as *mut ParkingThread,
            Isolate::main_thread_local_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
        );
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_IN_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_small_vector_small_in_background_thread_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_IN_BACKGROUND_THREAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SmallVectorSmallInBackgroundThread".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 420)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 420), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 420), UniquePtrDirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest>, UniquePtrDirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest>(TestFactoryImpl::<DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest>::new_direct_handles_container_test_small_vector_small_in_background_thread_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_IN_BACKGROUND_THREAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub setup: unsafe fn(
        *mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_IN_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTestVtable {
        destroy: DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest {
    pub base: TestWithIsolate,
}

impl DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrHeapNumberDirectHandleSmallVector,
            thread = make_unique_isolate_container_background_thread::<DirectHandleSmallVector<HeapNumber, 10>>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                42
            )
        );
        check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
        ParkingThread::parked_join_local_isolate(
            thread.arrow() as *mut ParkingThread,
            Isolate::main_thread_local_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
        );
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_IN_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_small_vector_big_in_background_thread_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_IN_BACKGROUND_THREAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(crate::lib::string::string::with_s(
                c"DirectHandlesContainerTest".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
            c"SmallVectorBigInBackgroundThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(crate::lib::string::string::with_s(
                    c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                428,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                428,
            ),
            UniquePtrDirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest>,
                        UniquePtrDirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest,
                    >(TestFactoryImpl::<
                        DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest,
                    >::new_direct_handles_container_test_small_vector_big_in_background_thread_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_IN_BACKGROUND_THREAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub setup: unsafe fn(
        *mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_IN_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTestVtable {
        destroy: DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest::destroy,
        delete: |p0| unsafe {
            DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTestUninitializedMinorGCTest {
    pub base: TestWithIsolate,
}

impl DirectHandleVectorTestUninitializedMinorGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let _vec = rt::scoped(DirectHandleVector::<string::String>::new_isolate(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            10,
        ));
        TestWithIsolate::invoke_minor_gc(
            this as *mut TestWithIsolate,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MINOR_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handle_vector_test_uninitialized_minor_gc_test_test_info() {
    *DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MINOR_GC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandleVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UninitializedMinorGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 476)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 476), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 476), UniquePtrDirectHandleVectorTestUninitializedMinorGCTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandleVectorTestUninitializedMinorGCTest>, UniquePtrDirectHandleVectorTestUninitializedMinorGCTest>(TestFactoryImpl::<DirectHandleVectorTestUninitializedMinorGCTest>::new_direct_handle_vector_test_uninitialized_minor_gc_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandleVectorTestUninitializedMinorGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MINOR_GC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTestUninitializedMinorGCTestVtable {
    pub destroy: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub delete: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub set_up: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub tear_down: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub test_body: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub setup: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MINOR_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandleVectorTestUninitializedMinorGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandleVectorTestUninitializedMinorGCTestVtable {
        destroy: DirectHandleVectorTestUninitializedMinorGCTest::destroy,
        delete: |p0| unsafe {
            DirectHandleVectorTestUninitializedMinorGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandleVectorTestUninitializedMinorGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTestUninitializedMajorGCTest {
    pub base: TestWithIsolate,
}

impl DirectHandleVectorTestUninitializedMajorGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let _vec = rt::scoped(DirectHandleVector::<string::String>::new_isolate(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            10,
        ));
        TestWithIsolate::invoke_major_gc(
            this as *mut TestWithIsolate,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MAJOR_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handle_vector_test_uninitialized_major_gc_test_test_info() {
    *DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MAJOR_GC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_s(c"DirectHandleVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UninitializedMajorGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_s(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 482)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 482), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 482), UniquePtrDirectHandleVectorTestUninitializedMajorGCTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DirectHandleVectorTestUninitializedMajorGCTest>, UniquePtrDirectHandleVectorTestUninitializedMajorGCTest>(TestFactoryImpl::<DirectHandleVectorTestUninitializedMajorGCTest>::new_direct_handle_vector_test_uninitialized_major_gc_test())).0) as *mut TestFactoryBase)
    };
}

impl DirectHandleVectorTestUninitializedMajorGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MAJOR_GC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTestUninitializedMajorGCTestVtable {
    pub destroy: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub delete: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub set_up: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub tear_down: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub test_body: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub setup: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MAJOR_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandleVectorTestUninitializedMajorGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandleVectorTestUninitializedMajorGCTestVtable {
        destroy: DirectHandleVectorTestUninitializedMajorGCTest::destroy,
        delete: |p0| unsafe {
            DirectHandleVectorTestUninitializedMajorGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DirectHandleVectorTestUninitializedMajorGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
