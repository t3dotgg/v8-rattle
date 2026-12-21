// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-prototype-unittest.cc

use std::ptr;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    UniquePtrConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest,
    UniquePtrConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest,
    UniquePtrConcurrentPrototypeTestProtoWalkBackgroundTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::VectorJSObjectHandle;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, NewJSObjectType, ShouldThrow, ThreadKind};
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_js_object_map;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_null;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::String;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const NUM_HANDLES: i32 = HANDLE_BLOCK_SIZE * 2 + HANDLE_BLOCK_SIZE / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub handles: VectorJSObjectHandle,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub sema_started: Ptr<Semaphore>,
}

rt::derives!(ConcurrentSearchThread, base: Thread);

impl ConcurrentSearchThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConcurrentSearchThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.ph.destroy::<(), (), (), ()>();
        self.handles.destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        handles: Ptr<VectorJSObjectHandle>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        sema_started: Ptr<Semaphore>,
    ) {
        let _ph = rt::guard(ph.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_SEARCH_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().handles = VectorJSObjectHandle::new_move(handles);
        self.m().ph = unique_ptr::new_move(ph.p());
        self.m().sema_started = sema_started;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::new_move(self.ph.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        for _ in 0..NUM_HANDLES {
            self.handles.push_back_move(local_heap.new_persistent_handle_object(*self.handles.index_mut(0)));
        }
        self.sema_started.signal();
        let begin = self.handles.begin_mut();
        let end = self.handles.end_mut();
        while !eq_wrap_iter(begin, end) {
            let js_obj = <DirectHandle<JSObject>>::from_handle(*begin.deref());
            // Walk up the prototype chain all the way to the top.
            let mut map =
                <DirectHandle<Map>>::with_object_and_local_heap(js_obj.map_with_tag(ACQUIRE_LOAD), local_heap);
            while !is_null(map.prototype().base) {
                let map_prototype_map = <DirectHandle<Map>>::with_object_and_local_heap(
                    map.prototype().base.map_with_tag(ACQUIRE_LOAD),
                    local_heap,
                );
                if !is_js_object_map(map_prototype_map.deref()) {
                    break;
                }
                map = map_prototype_map;
            }
            begin.inc();
        }
        check_eq!(self.handles.size() as i32, NUM_HANDLES * 2, c"static_cast<int>(handles_.size()) == kNumHandles * 2");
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
        type_info: ptr::null(),
        slots: ConcurrentSearchThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

/// Test to search on a background thread, while the main thread is idle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTestProtoWalkBackgroundTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentPrototypeTestProtoWalkBackgroundTest, base: TestWithContext);

impl ConcurrentPrototypeTestProtoWalkBackgroundTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        rt::scoped!(VectorJSObjectHandle, handles = VectorJSObjectHandle::new());
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
        );
        let js_object =
            factory.new_js_object(function, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
        let name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"property".p()));
        let value = DirectHandle::<Object, Handle<Object>>::from_handle_string(TestWithIsolate::make_string(
            self,
            c"dummy_value".p(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_handle(js_object),
            DirectHandle::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        for _ in 0..NUM_HANDLES {
            handles.push_back_move(ph.new_handle_handle(js_object));
        }
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = {
            let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
            let a = TestWithIsolate::i_isolate(self).heap_mut();
            rt::scoped!(VectorJSObjectHandle, t = VectorJSObjectHandle::new_move(handles.p()));
            p.construct(a, t.p(), unique_ptr::new_move(ph.p()), sema_started);
            unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p)
        });
        check!(thread.start(), c"thread->Start()");
        sema_started.wait();
        thread.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentPrototypeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProtoWalkBackground".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-prototype-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 73)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-prototype-unittest.cc".p(), 73), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-prototype-unittest.cc".p(), 73), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentPrototypeTestProtoWalkBackgroundTest>(TestFactoryImpl::<ConcurrentPrototypeTestProtoWalkBackgroundTest>::new_concurrent_prototype_test_proto_walk_background_test())).0).release().cast())
    };
}

impl ConcurrentPrototypeTestProtoWalkBackgroundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_TEST_VTABLE));
        // Test to search on a background thread, while the main thread is idle.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentPrototypeTestProtoWalkBackgroundTestVtable {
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

/// Test to search on a background thread, while the main thread modifies the
/// descriptor array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest, base: TestWithContext);

impl ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        rt::scoped!(VectorJSObjectHandle, handles = VectorJSObjectHandle::new());
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
        );
        let js_object =
            factory.new_js_object(function, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
        let name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"property".p()));
        let value = DirectHandle::<Object, Handle<Object>>::from_handle_string(TestWithIsolate::make_string(
            self,
            c"dummy_value".p(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_handle(js_object),
            DirectHandle::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        for _ in 0..NUM_HANDLES {
            handles.push_back_move(ph.new_handle_handle(js_object));
        }
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = {
            let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
            let a = TestWithIsolate::i_isolate(self).heap_mut();
            rt::scoped!(VectorJSObjectHandle, t = VectorJSObjectHandle::new_move(handles.p()));
            p.construct(a, t.p(), unique_ptr::new_move(ph.p()), sema_started);
            unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p)
        });
        check!(thread.start(), c"thread->Start()");
        sema_started.wait();
        // Exercise descriptor array.
        for i in 0..20i32 {
            let filler_name = TestWithIsolate::make_name(self, c"filler_property_".p(), i);
            let filler_value = DirectHandle::<Object, Handle<Object>>::from_handle_string(
                TestWithIsolate::make_string(self, c"dummy_value".p()),
            );
            JSObject::define_property_or_element_ignore_attributes(
                DirectHandle::from_handle(js_object),
                DirectHandle::from_direct_handle(filler_name),
                filler_value,
                NONE,
            )
            .check();
        }
        thread.join();
    }
}

pub static CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_DESCRIPTOR_ARRAY_WRITE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_prototype_test_proto_walk_background_descriptor_array_write_test_test_info() {
    *CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_DESCRIPTOR_ARRAY_WRITE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentPrototypeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProtoWalkBackground_DescriptorArrayWrite".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-prototype-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 109)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-prototype-unittest.cc".p(), 109), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-prototype-unittest.cc".p(), 109), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest>(TestFactoryImpl::<ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest>::new_concurrent_prototype_test_proto_walk_background_descriptor_array_write_test())).0).release().cast())
    };
}

impl ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_DESCRIPTOR_ARRAY_WRITE_TEST_VTABLE));
        // Test to search on a background thread, while the main thread modifies the
        // descriptor array.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentPrototypeTestProtoWalkBackgroundDescriptorArrayWriteTestVtable {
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
pub struct ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest, base: TestWithContext);

impl ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        rt::scoped!(VectorJSObjectHandle, handles = VectorJSObjectHandle::new());
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
        );
        let js_object =
            factory.new_js_object(function, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
        for _ in 0..NUM_HANDLES {
            handles.push_back_move(ph.new_handle_handle(js_object));
        }
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = {
            let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
            let a = TestWithIsolate::i_isolate(self).heap_mut();
            rt::scoped!(VectorJSObjectHandle, t = VectorJSObjectHandle::new_move(handles.p()));
            p.construct(a, t.p(), unique_ptr::new_move(ph.p()), sema_started);
            unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p)
        });
        check!(thread.start(), c"thread->Start()");
        // The prototype chain looks like this JSObject -> Object -> null. Change the
        // prototype of the js_object to be JSObject -> null, and then back a bunch of
        // times.
        let map = <DirectHandle<Map>>::with_object(js_object.map(), TestWithIsolate::i_isolate(self));
        let mut old_proto =
            Handle_2::<HeapObject>::with_object_heap_object(map.prototype().base, TestWithIsolate::i_isolate(self));
        rt::dcheck!(!is_null(old_proto.deref_heap_object()));
        let mut new_proto = Handle_2::<HeapObject>::with_object_heap_object(
            old_proto.map().prototype().base,
            TestWithIsolate::i_isolate(self),
        );
        sema_started.wait();
        for i in 0..20i32 {
            check!(Ptr::to(&mut JSReceiver::set_prototype(TestWithIsolate::i_isolate(self), DirectHandle::from_handle_js_object(js_object), DirectHandle::<Object, Handle<Object>>::from_handle_heap_object(*if i % 2 == 0 { new_proto.p() } else { old_proto.p() }), false, ShouldThrow::DontThrow)).from_just_move(), c"JSReceiver::SetPrototype(i_isolate(), js_object, i % 2 == 0 ? new_proto : old_proto, false, kDontThrow) .FromJust()");
        }
        thread.join();
    }
}

pub static CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_PROTOTYPE_CHAIN_WRITE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_prototype_test_proto_walk_background_prototype_chain_write_test_test_info() {
    *CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_PROTOTYPE_CHAIN_WRITE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentPrototypeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProtoWalkBackground_PrototypeChainWrite".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-prototype-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 152)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-prototype-unittest.cc".p(), 152), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-prototype-unittest.cc".p(), 152), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest>(TestFactoryImpl::<ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest>::new_concurrent_prototype_test_proto_walk_background_prototype_chain_write_test())).0).release().cast())
    };
}

impl ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_PROTOTYPE_TEST_PROTO_WALK_BACKGROUND_PROTOTYPE_CHAIN_WRITE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentPrototypeTestProtoWalkBackgroundPrototypeChainWriteTestVtable {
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
