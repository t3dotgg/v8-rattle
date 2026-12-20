// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-descriptor-array-unittest.cc

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest,
    UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectTest, UniquePtrConcurrentSearchThread,
    UniquePtrPersistentHandles, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorJSObjectHandleAllocator;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, NewJSObjectType, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, is_unique_name_name};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub const NUM_HANDLES: i32 = HANDLE_BLOCK_SIZE * 2 + HANDLE_BLOCK_SIZE / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub handles: VectorJSObjectHandleAllocator,
    pub ph: UniquePtrPersistentHandles,
    pub name: Handle<Name>,
    pub sema_started: *mut Semaphore,
}

impl ConcurrentSearchThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrPersistentHandles::destroy_2::<()>(&raw mut (*this).ph);
        VectorJSObjectHandleAllocator::destroy(&raw mut (*this).handles);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        handles: *mut VectorJSObjectHandleAllocator,
        mut ph: UniquePtrPersistentHandles,
        name: Handle<Name>,
        sema_started: *mut Semaphore,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const CONCURRENT_SEARCH_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).handles = VectorJSObjectHandleAllocator::new_move(handles);
        (*this).ph = UniquePtrPersistentHandles::new_move(&raw mut ph);
        (*this).name = name;
        (*this).sema_started = sema_started;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::new_move(&raw mut (*this).ph),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        for _ in 0..NUM_HANDLES {
            VectorJSObjectHandleAllocator::push_back_move_move(
                &raw mut (*this).handles,
                LocalHeap::new_persistent_handle_object::<JSObject>(
                    local_heap,
                    *VectorJSObjectHandleAllocator::index(&raw mut (*this).handles, 0),
                ),
            );
        }
        Semaphore::signal((*this).sema_started);
        let mut begin = VectorJSObjectHandleAllocator::begin(&raw mut (*this).handles);
        let end = VectorJSObjectHandleAllocator::end(&raw mut (*this).handles);
        while !eq_wrap_iter::<Handle<JSObject>>(begin, end) {
            let handle = DirectHandle::<JSObject>::from_handle(*begin.deref());
            // Lookup the named property on the {map}.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_unique_name_name((*this).name.deref())),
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc"
                                    .as_ptr(),
                                __size: 68,
                                _of: std::marker::PhantomData,
                            },
                            53,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsUniqueName(*name_)".as_ptr(),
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
            let map = DirectHandle::<Map>::with_object_and_local_heap::<Tagged<Map>>(
                HeapObject::map(handle.arrow().arrow().arrow() as *const HeapObject),
                local_heap,
            );
            let descriptors = DirectHandle::<DescriptorArray>::with_object_and_local_heap::<Tagged<DescriptorArray>>(
                Map::instance_descriptors_with_acquire_load_tag(map.arrow().arrow().arrow(), ACQUIRE_LOAD),
                local_heap,
            );
            let is_background_thread = true;
            let number = DescriptorArray::search_map(
                descriptors.arrow().arrow().arrow(),
                (*this).name.deref(),
                map.deref(),
                is_background_thread,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(number.is_found()),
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc"
                                    .as_ptr(),
                                __size: 68,
                                _of: std::marker::PhantomData,
                            },
                            61,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"number.is_found()".as_ptr(),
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
            __wrap_iter::<*mut Handle<JSObject>>::inc_2(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"static_cast<int>(handles_.size())".as_ptr(),
                c"kNumHandles * 2".as_ptr(),
                &(VectorJSObjectHandleAllocator::size(&raw const (*this).handles) as i32),
                &(NUM_HANDLES * 2),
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
                        c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentSearchThread),
    pub delete: unsafe fn(*mut ConcurrentSearchThread),
    pub run: unsafe fn(*mut ConcurrentSearchThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentSearchThread),
    pub dispatch: unsafe fn(*mut ConcurrentSearchThread),
}

pub static CONCURRENT_SEARCH_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentSearchThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentSearchThreadVtable {
            destroy: ConcurrentSearchThread::destroy,
            delete: |p0| unsafe {
                ConcurrentSearchThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentSearchThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

/// Uses linear search on a flat object, with up to 8 elements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        rt::scoped!(VectorJSObjectHandleAllocator, handles = VectorJSObjectHandleAllocator::new());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        ));
        let js_object = Factory::new_js_object(
            factory,
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let name = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"property".as_ptr());
        let value = DirectHandle::<Object>::from_handle_string(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"dummy_value".as_ptr(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_handle(js_object),
            DirectHandle::<Name>::from_handle_string(name),
            value,
            NONE,
        )
        .check();
        for _ in 0..NUM_HANDLES {
            VectorJSObjectHandleAllocator::push_back_move_move(
                &raw mut handles,
                PersistentHandles::new_handle_handle::<JSObject>(ph.arrow(), js_object),
            );
        }
        let persistent_name =
            Handle::<Name>::from_handle::<String>(PersistentHandles::new_handle_handle::<String>(ph.arrow(), name));
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(
            UniquePtrConcurrentSearchThread,
            thread = {
                rt::temp!(t, VectorJSObjectHandleAllocator);
                let p = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
                ConcurrentSearchThread::construct(
                    p,
                    Isolate::heap(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                    )),
                    {
                        *t.p() = VectorJSObjectHandleAllocator::new_move(&raw mut handles);
                        t.live()
                    },
                    UniquePtrPersistentHandles::new_move(&raw mut ph),
                    persistent_name,
                    sema_started,
                );
                UniquePtrConcurrentSearchThread::with_p(p)
            }
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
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
        Semaphore::wait(sema_started);
        // Exercise descriptor in main thread too.
        for i in 0..7i32 {
            let filler_name = WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_name(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"filler_property_".as_ptr(),
                i,
            );
            let filler_value = DirectHandle::<Object>::from_handle_string(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"dummy_value".as_ptr(),
            ));
            JSObject::define_property_or_element_ignore_attributes(
                DirectHandle::<JSObject>::from_handle(js_object),
                DirectHandle::<Name>::from_direct_handle(filler_name),
                filler_value,
                NONE,
            )
            .check();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"js_object->map()->NumberOfOwnDescriptors()".as_ptr(),
                c"8".as_ptr(),
                &Map::number_of_own_descriptors(
                    HeapObject::map(js_object.arrow().arrow() as *const HeapObject).arrow(),
                ),
                &8,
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
                        c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentDescriptorArrayTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"LinearSearchFlatObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest>>(TestFactoryImplVtable::<ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest>::new_concurrent_descriptor_array_test_linear_search_flat_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Uses linear search on a flat object, with up to 8 elements.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTestLinearSearchFlatObjectTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub delete: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub set_up: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub tear_down: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub test_body: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub setup:
        unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentDescriptorArrayTestLinearSearchFlatObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentDescriptorArrayTestLinearSearchFlatObjectTestVtable {
        destroy: ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest::destroy,
        delete: |p0| unsafe {
            ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Uses linear search on a flat object, which has more than 8 elements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        rt::scoped!(VectorJSObjectHandleAllocator, handles = VectorJSObjectHandleAllocator::new());
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        ));
        let js_object = Factory::new_js_object(
            factory,
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let name = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"property".as_ptr());
        let value = DirectHandle::<Object>::from_handle_string(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"dummy_value".as_ptr(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_handle(js_object),
            DirectHandle::<Name>::from_handle_string(name),
            value,
            NONE,
        )
        .check();
        // If we have more than 8 properties we would do a binary search. However,
        // since we are going search in a background thread, we force a linear search
        // that is safe to do in the background.
        for i in 0..10i32 {
            let filler_name = WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_name(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"filler_property_".as_ptr(),
                i,
            );
            let filler_value = DirectHandle::<Object>::from_handle_string(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"dummy_value".as_ptr(),
            ));
            JSObject::define_property_or_element_ignore_attributes(
                DirectHandle::<JSObject>::from_handle(js_object),
                DirectHandle::<Name>::from_direct_handle(filler_name),
                filler_value,
                NONE,
            )
            .check();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"js_object->map()->NumberOfOwnDescriptors()".as_ptr(),
                c"8".as_ptr(),
                &Map::number_of_own_descriptors(
                    HeapObject::map(js_object.arrow().arrow() as *const HeapObject).arrow(),
                ),
                &8,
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
                        c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for _ in 0..NUM_HANDLES {
            VectorJSObjectHandleAllocator::push_back_move_move(
                &raw mut handles,
                PersistentHandles::new_handle_handle::<JSObject>(ph.arrow(), js_object),
            );
        }
        let persistent_name =
            Handle::<Name>::from_handle::<String>(PersistentHandles::new_handle_handle::<String>(ph.arrow(), name));
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(
            UniquePtrConcurrentSearchThread,
            thread = {
                rt::temp!(t, VectorJSObjectHandleAllocator);
                let p = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
                ConcurrentSearchThread::construct(
                    p,
                    Isolate::heap(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                    )),
                    {
                        *t.p() = VectorJSObjectHandleAllocator::new_move(&raw mut handles);
                        t.live()
                    },
                    UniquePtrPersistentHandles::new_move(&raw mut ph),
                    persistent_name,
                    sema_started,
                );
                UniquePtrConcurrentSearchThread::with_p(p)
            }
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                            __size: 68,
                            _of: std::marker::PhantomData,
                        },
                        166,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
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
        Semaphore::wait(sema_started);
        // Exercise descriptor in main thread too.
        for i in 10..20i32 {
            let filler_name = WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_name(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"filler_property_".as_ptr(),
                i,
            );
            let filler_value = DirectHandle::<Object>::from_handle_string(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"dummy_value".as_ptr(),
            ));
            JSObject::define_property_or_element_ignore_attributes(
                DirectHandle::<JSObject>::from_handle(js_object),
                DirectHandle::<Name>::from_direct_handle(filler_name),
                filler_value,
                NONE,
            )
            .check();
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_MANY_ELEMENTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_descriptor_array_test_linear_search_flat_object_many_elements_test_test_info() {
    *CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_MANY_ELEMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentDescriptorArrayTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"LinearSearchFlatObject_ManyElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest>>(TestFactoryImplVtable::<ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest>::new_concurrent_descriptor_array_test_linear_search_flat_object_many_elements_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_MANY_ELEMENTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Uses linear search on a flat object, which has more than 8 elements.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub delete: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub set_up: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub tear_down: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub test_body: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub setup: unsafe fn(
        *mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_MANY_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTestVtable {
        destroy: ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest::destroy,
        delete: |p0| unsafe {
            ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
