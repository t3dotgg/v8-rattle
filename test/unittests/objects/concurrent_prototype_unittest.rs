// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-prototype-unittest.cc

use crate::include::v8_maybe::Maybe;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest,
    UniquePtrConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest,
    UniquePtrConcurrentPrototypeTestProtoWalkBackgroundTest, UniquePtrConcurrentSearchThread_3,
    UniquePtrPersistentHandles, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorJSObjectHandleAllocator;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, NewJSObjectType, ShouldThrow, ThreadKind};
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
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_js_object_map;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_null;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub const NUM_HANDLES: i32 = HANDLE_BLOCK_SIZE * 2 + HANDLE_BLOCK_SIZE / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub handles: VectorJSObjectHandleAllocator,
    pub ph: UniquePtrPersistentHandles,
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
        sema_started: *mut Semaphore,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const CONCURRENT_SEARCH_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).handles = VectorJSObjectHandleAllocator::new_move(handles);
        (*this).ph = UniquePtrPersistentHandles::new_move(&raw mut ph);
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
            let js_obj = DirectHandle::<JSObject>::from_handle(*begin.deref());
            // Walk up the prototype chain all the way to the top.
            let mut map = DirectHandle::<Map>::with_object_and_local_heap::<Tagged<Map>>(
                HeapObject::map_with_tag(js_obj.arrow().arrow().arrow() as *const HeapObject, ACQUIRE_LOAD),
                local_heap,
            );
            while !is_null(Map::prototype(map.arrow().arrow().arrow()).base) {
                let map_prototype_map = DirectHandle::<Map>::with_object_and_local_heap::<Tagged<Map>>(
                    HeapObject::map_with_tag(Map::prototype(map.arrow().arrow().arrow()).base.arrow(), ACQUIRE_LOAD),
                    local_heap,
                );
                if !is_js_object_map(map_prototype_map.deref()) {
                    break;
                }
                map = map_prototype_map;
            }
            __wrap_iter::<*mut Handle<JSObject>>::inc_2(&raw mut begin);
        }
        check_eq!(
            VectorJSObjectHandleAllocator::size(&raw const (*this).handles) as i32,
            NUM_HANDLES * 2,
            c"static_cast<int>(handles_.size()) == kNumHandles * 2"
        );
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

/// Test to search on a background thread, while the main thread is idle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTestProtoWalkBackgroundTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentPrototypeTestProtoWalkBackgroundTest {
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
        let name = DirectHandle::<String>::from_handle(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"property".as_ptr(),
        ));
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
            DirectHandle::<Name>::from_direct_handle(name),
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
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(
            UniquePtrConcurrentSearchThread_3,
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
                    sema_started,
                );
                UniquePtrConcurrentSearchThread_3::with_p(p)
            }
        );
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(sema_started);
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentPrototypeTestProtoWalkBackgroundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentPrototypeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProtoWalkBackground".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrConcurrentPrototypeTestProtoWalkBackgroundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentPrototypeTestProtoWalkBackgroundTest>>(TestFactoryImplVtable::<ConcurrentPrototypeTestProtoWalkBackgroundTest>::new_concurrent_prototype_test_proto_walk_background_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentPrototypeTestProtoWalkBackgroundTest {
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
            &raw const CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test to search on a background thread, while the main thread is idle.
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
pub struct ConcurrentPrototypeTestProtoWalkBackgroundTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundTest),
    pub delete: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundTest),
    pub set_up: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundTest),
    pub tear_down: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundTest),
    pub test_body: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundTest),
    pub setup: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentPrototypeTestProtoWalkBackgroundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentPrototypeTestProtoWalkBackgroundTestVtable {
        destroy: ConcurrentPrototypeTestProtoWalkBackgroundTest::destroy,
        delete: |p0| unsafe {
            ConcurrentPrototypeTestProtoWalkBackgroundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentPrototypeTestProtoWalkBackgroundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test to search on a background thread, while the main thread modifies the
/// descriptor array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest {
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
        let name = DirectHandle::<String>::from_handle(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"property".as_ptr(),
        ));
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
            DirectHandle::<Name>::from_direct_handle(name),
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
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(
            UniquePtrConcurrentSearchThread_3,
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
                    sema_started,
                );
                UniquePtrConcurrentSearchThread_3::with_p(p)
            }
        );
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(sema_started);
        // Exercise descriptor array.
        for i in 0..20i32 {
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

pub static CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_DESCRIPTOR_ARRAY_WRITE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_prototype_test_proto_walk_background_descriptor_array_write_test_test_info() {
    *CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_DESCRIPTOR_ARRAY_WRITE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentPrototypeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProtoWalkBackground_DescriptorArrayWrite".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest>>(TestFactoryImplVtable::<ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest>::new_concurrent_prototype_test_proto_walk_background_descriptor_array_write_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest {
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
            &raw const CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_DESCRIPTOR_ARRAY_WRITE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Test to search on a background thread, while the main thread modifies the
        // descriptor array.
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
pub struct ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest),
    pub delete: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest),
    pub set_up: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest),
    pub tear_down: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest),
    pub test_body: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest),
    pub setup: unsafe fn(
        *mut ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_DESCRIPTOR_ARRAY_WRITE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTestVtable {
        destroy: ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest::destroy,
        delete: |p0| unsafe {
            ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest {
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
        for _ in 0..NUM_HANDLES {
            VectorJSObjectHandleAllocator::push_back_move_move(
                &raw mut handles,
                PersistentHandles::new_handle_handle::<JSObject>(ph.arrow(), js_object),
            );
        }
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(
            UniquePtrConcurrentSearchThread_3,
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
                    sema_started,
                );
                UniquePtrConcurrentSearchThread_3::with_p(p)
            }
        );
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        // The prototype chain looks like this JSObject -> Object -> null. Change the
        // prototype of the js_object to be JSObject -> null, and then back a bunch of
        // times.
        let map = DirectHandle::<Map>::with_object(HeapObject::map(js_object.arrow().arrow() as *const HeapObject), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let mut old_proto = Handle::<HeapObject>::with_object_heap_object(Map::prototype(map.arrow().arrow().arrow()).base, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let mut new_proto = Handle::<HeapObject>::with_object_heap_object(Map::prototype(HeapObject::map(old_proto.arrow_heap_object().arrow()).arrow()).base, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        Semaphore::wait(sema_started);
        for i in 0..20i32 {
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::set_prototype(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_handle_js_object(js_object), DirectHandle::<Object>::from_handle_heap_object(*if i % 2 == 0 { &raw mut new_proto } else { &raw mut old_proto }), false, ShouldThrow::DontThrow)), c"JSReceiver::SetPrototype(i_isolate(), js_object, i % 2 == 0 ? new_proto : old_proto, false, kDontThrow) .FromJust()");
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_PROTOTYPE_CHAIN_WRITE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_prototype_test_proto_walk_background_prototype_chain_write_test_test_info() {
    *CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_PROTOTYPE_CHAIN_WRITE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentPrototypeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProtoWalkBackground_PrototypeChainWrite".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    152,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                152,
            ),
            UniquePtrConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest>>(TestFactoryImplVtable::<ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest>::new_concurrent_prototype_test_proto_walk_background_prototype_chain_write_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest {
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
            &raw const CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_PROTOTYPE_CHAIN_WRITE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
pub struct ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest),
    pub delete: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest),
    pub set_up: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest),
    pub tear_down: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest),
    pub test_body: unsafe fn(*mut ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest),
    pub setup: unsafe fn(
        *mut ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_PROTOTYPE_CHAIN_WRITE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTestVtable {
        destroy: ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest::destroy,
        delete: |p0| unsafe {
            ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
